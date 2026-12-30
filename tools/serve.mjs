// The local runtime of teigdeig: both Workers in one Miniflare, routed by
// hostname, with empty databases and an empty bucket that live in memory.
//
// Usage:
//     node tools/serve.mjs [--port PORT] [--for-tests]
//
// When the runtime is ready it prints one line of JSON with the port, the
// hostname of the studio, the development key and the operator. It runs
// until its standard input closes or it is told to stop.
//
// With --for-tests two more Workers run, each on a hostname of its own.
// Neither is a part of teigdeig, and neither exists anywhere but here:
//
//   * the probe (workers/probe), which tries the adapters of the Workers
//     on a database and a bucket of its own;
//   * a Worker that is written in this file, which lets a test damage what
//     was published: it puts objects into the bucket of published releases
//     and removes them, as nothing of teigdeig can.
//
// Environment:
//     TEIGDEIG_DEVELOPMENT_KEY  the key of the development sign-in; a new
//                               random key for every run when unset
//
// The bindings come from the Workers' own wrangler.jsonc, so the local
// runtime and a later deployment cannot name them differently. The Workers
// must have been built: `python3 tools/dev.py build`.

import { randomBytes } from "node:crypto";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import path from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";

import { Miniflare, convertV4MiniflareOptions } from "miniflare";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

/** The hostname of the studio in the local runtime. */
const STUDIO_HOST = "studio.localhost";
/** The hostnames of the two Workers that run for tests only. */
const PROBE_HOST = "probe.localhost";
const DAMAGE_HOST = "damage.localhost";
/** The principal that is the operator in the local runtime. */
const OPERATOR = "prn_00000000000000000000000001";

function fail(message) {
  console.error(`serve: ${message}`);
  process.exit(2);
}

/** Reads a wrangler.jsonc: JSON with comments on lines of their own. */
function readConfig(worker) {
  const file = path.join(ROOT, "workers", worker, "wrangler.jsonc");
  const text = readFileSync(file, "utf8")
    .split("\n")
    .filter((line) => !line.trimStart().startsWith("//"))
    .join("\n");
  return JSON.parse(text);
}

/** The modules of a built Worker, its entry first. */
function modulesOf(worker, config) {
  const root = path.join(ROOT, "workers", worker, path.dirname(config.main));
  const main = path.join(ROOT, "workers", worker, config.main);
  if (!existsSync(main)) {
    fail(`the Worker ${worker} is not built; run: python3 tools/dev.py build`);
  }
  const found = [];
  const walk = (directory) => {
    for (const entry of readdirSync(directory, { withFileTypes: true })) {
      const full = path.join(directory, entry.name);
      if (entry.isDirectory()) walk(full);
      else if (/\.(js|mjs)$/.test(entry.name)) found.push({ type: "ESModule", path: full });
      else if (entry.name.endsWith(".wasm")) found.push({ type: "CompiledWasm", path: full });
    }
  };
  walk(root);
  const rank = (module) => (module.path === main ? 0 : 1);
  found.sort((a, b) => rank(a) - rank(b) || a.path.localeCompare(b.path));
  return { modules: found, modulesRoot: root };
}

/** The options of one Worker, from its own configuration. */
function workerOf(worker, routes, bindings) {
  const config = readConfig(worker);
  const named = (list, name) =>
    Object.fromEntries((list ?? []).map((item) => [item.binding, item[name]]));
  return {
    name: worker,
    ...modulesOf(worker, config),
    compatibilityDate: config.compatibility_date,
    routes,
    bindings,
    r2Buckets: named(config.r2_buckets, "bucket_name"),
    d1Databases: named(config.d1_databases, "database_name"),
    migrations: (config.d1_databases ?? [])
      .filter((database) => database.migrations_dir !== undefined)
      .map((database) => ({
        binding: database.binding,
        directory: path.join(ROOT, "workers", worker, database.migrations_dir),
      })),
  };
}

/**
 * The Worker that lets a test damage what was published. A request names
 * an object by its path: PUT puts the body there, with the digest that the
 * query names or with none, and DELETE removes the object.
 */
const DAMAGE = `
export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    const key = decodeURIComponent(url.pathname.slice(1));
    if (request.method === "DELETE") {
      await env.PUBLISHED.delete(key);
      return new Response(null, { status: 204 });
    }
    if (request.method === "PUT") {
      const sha256 = url.searchParams.get("sha256");
      const options = sha256 === null ? {} : { sha256 };
      await env.PUBLISHED.put(key, await request.arrayBuffer(), options);
      return new Response(null, { status: 204 });
    }
    return new Response(null, { status: 405 });
  },
};
`;

/**
 * The statements of a migration: comments removed, split at the semicolons
 * that end a statement. A semicolon or two hyphens inside a text literal
 * are part of the text.
 */
function statementsOf(file) {
  const sql = readFileSync(file, "utf8");
  const statements = [];
  let current = "";
  let inText = false;
  for (let at = 0; at < sql.length; at += 1) {
    const character = sql[at];
    if (inText) {
      current += character;
      if (character === "'") inText = false;
    } else if (character === "'") {
      current += character;
      inText = true;
    } else if (character === "-" && sql[at + 1] === "-") {
      const end = sql.indexOf("\n", at);
      at = end === -1 ? sql.length : end - 1;
    } else if (character === ";") {
      statements.push(current);
      current = "";
    } else {
      current += character;
    }
  }
  if (inText) fail(`${file}: a text literal does not end`);
  statements.push(current);
  return statements.map((statement) => statement.trim()).filter((statement) => statement.length > 0);
}

async function migrate(miniflare, worker) {
  for (const { binding, directory } of worker.migrations) {
    const database = await miniflare.getD1Database(binding, worker.name);
    const files = readdirSync(directory).filter((name) => name.endsWith(".sql")).sort();
    for (const name of files) {
      const statements = statementsOf(path.join(directory, name));
      await database.batch(statements.map((statement) => database.prepare(statement)));
    }
  }
}

function portOf(argv) {
  const at = argv.indexOf("--port");
  if (at === -1) return 8787;
  const port = Number(argv[at + 1]);
  if (!Number.isInteger(port) || port < 0 || port > 65535) fail("--port needs a number");
  return port;
}

const key = process.env.TEIGDEIG_DEVELOPMENT_KEY ?? randomBytes(32).toString("hex");

// The public Worker is first: a request that no route names goes to it,
// and never to the studio.
const delivery = workerOf("delivery", ["*/*"], {});
const studio = workerOf("studio", [`${STUDIO_HOST}/*`], {
  TEIGDEIG_ENVIRONMENT: "development",
  TEIGDEIG_STUDIO_HOSTS: STUDIO_HOST,
  TEIGDEIG_RESERVED_SUFFIXES: "",
  TEIGDEIG_DEVELOPMENT_KEY: key,
  TEIGDEIG_OPERATOR: OPERATOR,
});

const strip = ({ migrations, ...options }) => options;
const forTests = process.argv.includes("--for-tests");
const onlyForTests = forTests
  ? [
      strip(workerOf("probe", [`${PROBE_HOST}/*`], { TEIGDEIG_ENVIRONMENT: "development" })),
      {
        name: "damage",
        modules: true,
        script: DAMAGE,
        compatibilityDate: delivery.compatibilityDate,
        routes: [`${DAMAGE_HOST}/*`],
        r2Buckets: delivery.r2Buckets,
      },
    ]
  : [];
const miniflare = new Miniflare(
  convertV4MiniflareOptions({
    host: "127.0.0.1",
    port: portOf(process.argv),
    workers: [strip(delivery), strip(studio), ...onlyForTests],
  }),
);

let stopping = false;
async function stop() {
  if (stopping) return;
  stopping = true;
  await miniflare.dispose();
  process.exit(0);
}
process.on("SIGINT", stop);
process.on("SIGTERM", stop);
process.stdin.on("end", stop);
process.stdin.resume();

try {
  const url = await miniflare.ready;
  await migrate(miniflare, studio);
  console.log(
    JSON.stringify({
      ready: true,
      port: Number(url.port),
      studio_host: STUDIO_HOST,
      key,
      operator: OPERATOR,
      probe_host: forTests ? PROBE_HOST : null,
      damage_host: forTests ? DAMAGE_HOST : null,
    }),
  );
} catch (error) {
  console.error(`serve: ${error?.stack ?? error}`);
  await miniflare.dispose();
  process.exit(1);
}
