//! What the scenario tests have in common: a stage with a world on it, and
//! short ways to do what a scenario needs before its point.

use std::collections::BTreeMap;
use std::rc::Rc;

use serde_json::{Map, Value, json};
use teigdeig_app::access::{self, TenantSession};
use teigdeig_app::authoring::{self, EntryDetail, NewEntry};
use teigdeig_app::control::{self, NewTenant, ReservedHostnames};
use teigdeig_app::error::AppError;
use teigdeig_app::publishing::{self, PublicationRequest, RequestedPublication};
use teigdeig_app::registry::{HostRecord, SiteRecord, TenantRecord};
use teigdeig_app::tenant_data::PublicationRecord;
use teigdeig_core::authz::{OperatorAccess, Role, authorize_operator};
use teigdeig_core::digest::Sha256;
use teigdeig_core::hostname::Hostname;
use teigdeig_core::id::{EntryId, PrincipalId, TenantId};
use teigdeig_core::publication::{IdempotencyKey, PublicationState};
use teigdeig_core::release::{Manifest, SitePointer, keys};
use teigdeig_core::slug::Slug;
use teigdeig_core::time::Timestamp;
use teigdeig_delivery::{Answer, Body, Method, PublicRequest, answer};

use crate::run;
use crate::world::World;

/// A world with an operator. A clone is another hand on the same world.
#[derive(Clone)]
pub struct Stage {
    pub world: Rc<World>,
    pub operator: OperatorAccess,
}

/// A tenant with its first site, its owner and a hostname: one parcel.
#[derive(Clone)]
pub struct Parcel {
    pub tenant: TenantRecord,
    pub site: SiteRecord,
    pub owner: PrincipalId,
    pub host: Hostname,
}

/// What the public sees of a site: every path and its body.
pub type Public = BTreeMap<String, String>;

pub fn slug(text: &str) -> Slug {
    Slug::parse(text).expect("a slug")
}

pub fn key(text: &str) -> IdempotencyKey {
    IdempotencyKey::parse(text).expect("a key")
}

pub fn article_fields(title: &str) -> Map<String, Value> {
    match json!({ "title": title, "body": format!("The body of {title}.") }) {
        Value::Object(map) => map,
        other => panic!("not an object: {other}"),
    }
}

impl Stage {
    pub fn new() -> Self {
        let world = Rc::new(World::new().expect("the migrations apply"));
        let principal = PrincipalId::from_parts(Timestamp::EPOCH, 0);
        let operator = authorize_operator(principal, Some(principal)).expect("the operator");
        Self { world, operator }
    }

    pub fn principal(&self, name: &str) -> PrincipalId {
        run(control::create_principal(
            &*self.world,
            &self.operator,
            name,
        ))
        .expect("a principal")
        .id
    }

    /// Creates a tenant, with an owner and the hostname `www.{name}.example`.
    pub fn parcel(&self, name: &str) -> Parcel {
        let owner = self.principal(&format!("Owner of {name}"));
        let created = run(control::create_tenant(
            &*self.world,
            &self.operator,
            NewTenant {
                slug: slug(name),
                name: format!("The {name} bakery"),
                owner,
            },
        ))
        .expect("a tenant");
        let host = Hostname::parse(&format!("www.{name}.example")).expect("a hostname");
        run(control::bind_hostname(
            &*self.world,
            &self.operator,
            &ReservedHostnames::default(),
            HostRecord {
                hostname: host.clone(),
                tenant: created.tenant.id,
                site: created.site.id,
            },
        ))
        .expect("a binding");
        Parcel {
            tenant: created.tenant,
            site: created.site,
            owner,
            host,
        }
    }

    pub fn try_session(
        &self,
        principal: PrincipalId,
        tenant: TenantId,
    ) -> Result<TenantSession<'_, World>, AppError> {
        run(access::open_session(&*self.world, principal, tenant))
    }

    pub fn session(&self, principal: PrincipalId, tenant: TenantId) -> TenantSession<'_, World> {
        self.try_session(principal, tenant).expect("a session")
    }

    pub fn owner(&self, parcel: &Parcel) -> TenantSession<'_, World> {
        self.session(parcel.owner, parcel.tenant.id)
    }

    /// Creates a principal and makes it a member of the parcel.
    pub fn member(&self, parcel: &Parcel, role: Role) -> TenantSession<'_, World> {
        let principal = self.principal(&format!("A {role} of {}", parcel.tenant.slug));
        run(control::set_tenant_member(
            &self.owner(parcel),
            principal,
            role,
        ))
        .expect("a member");
        self.session(principal, parcel.tenant.id)
    }

    pub fn article(
        &self,
        session: &TenantSession<'_, World>,
        name: &str,
        title: &str,
    ) -> EntryDetail {
        run(authoring::create_entry(
            session,
            NewEntry {
                schema: "article".into(),
                slug: slug(name),
                fields: article_fields(title),
            },
        ))
        .expect("an entry")
    }

    pub fn revise(
        &self,
        session: &TenantSession<'_, World>,
        id: EntryId,
        based_on: u32,
        title: &str,
    ) -> u32 {
        run(authoring::save_revision(
            session,
            id,
            based_on,
            &article_fields(title),
        ))
        .expect("a revision")
        .revision
        .number
    }

    pub fn ready(&self, session: &TenantSession<'_, World>, id: EntryId, revision: Option<u32>) {
        run(authoring::mark_ready(session, id, revision)).expect("marked");
    }

    /// Creates an article and marks its first revision ready.
    pub fn ready_article(
        &self,
        session: &TenantSession<'_, World>,
        name: &str,
        title: &str,
    ) -> EntryId {
        let id = self.article(session, name, title).entry.id;
        self.ready(session, id, Some(1));
        id
    }

    /// Asks for a publication, and says with the publication whether this
    /// request made it.
    pub fn request(
        &self,
        session: &TenantSession<'_, World>,
        parcel: &Parcel,
        what: PublicationRequest,
        with: &str,
    ) -> Result<RequestedPublication, AppError> {
        run(publishing::request(
            session,
            parcel.site.id,
            what,
            key(with),
        ))
    }

    pub fn try_publish(
        &self,
        session: &TenantSession<'_, World>,
        parcel: &Parcel,
        with: &str,
    ) -> Result<PublicationRecord, AppError> {
        self.request(session, parcel, PublicationRequest::Publish, with)
            .map(|requested| requested.publication)
    }

    /// Publishes and expects the publication to end published.
    pub fn publish(
        &self,
        session: &TenantSession<'_, World>,
        parcel: &Parcel,
        with: &str,
    ) -> PublicationRecord {
        let publication = self
            .try_publish(session, parcel, with)
            .expect("a publication");
        assert_eq!(
            publication.state,
            PublicationState::Published,
            "{:?}",
            publication.failure
        );
        publication
    }

    /// The pointer of a parcel's site, read from the bucket.
    pub fn pointer(&self, parcel: &Parcel) -> SitePointer {
        let bytes = self
            .world
            .bucket
            .peek(&keys::pointer(parcel.tenant.id, parcel.site.id))
            .expect("a site has a pointer");
        SitePointer::from_bytes(&bytes).expect("a pointer")
    }

    /// Asks the public path, as the public does.
    pub fn ask(&self, host: &str, path: &str) -> Answer {
        run(answer(
            &self.world.bucket,
            &PublicRequest {
                method: Method::Get,
                host,
                path,
                if_none_match: None,
            },
        ))
    }

    /// The body that the public gets for a path, or `None` for a 404. The
    /// document is read from the bucket as the Worker reads it, and must
    /// have the size and the digest that the answer promised.
    pub fn get(&self, host: &str, path: &str) -> Option<String> {
        let answer = self.ask(host, path);
        match (answer.status, answer.body) {
            (404, _) => None,
            (200, Body::Document { key, sha256, bytes }) => {
                let body = self
                    .world
                    .bucket
                    .peek(&key)
                    .expect("a served document is stored");
                assert_eq!(body.len() as u64, bytes, "{path}");
                assert_eq!(Sha256::of(&body), sha256, "{path}");
                Some(String::from_utf8(body).expect("JSON is UTF-8"))
            }
            (status, body) => panic!("{host}{path}: {status} {body:?}"),
        }
    }

    /// The title of an article as the public sees it, or `None` when the
    /// public does not see the article.
    pub fn title(&self, parcel: &Parcel, name: &str) -> Option<String> {
        let path = format!("/content/v0/entries/article/{name}.json");
        let body = self.get(parcel.host.as_str(), &path)?;
        let document: Value = serde_json::from_str(&body).expect("a document is JSON");
        Some(
            document["fields"]["title"]
                .as_str()
                .expect("an article has a title")
                .to_owned(),
        )
    }

    /// Everything that the public sees on a parcel's hostname. The paths
    /// come from the manifest that the pointer names; every one of them is
    /// then asked for through the public path.
    pub fn public(&self, parcel: &Parcel) -> Public {
        let Some(active) = self.pointer(parcel).active else {
            assert_eq!(
                self.get(parcel.host.as_str(), "/content/v0/index.json"),
                None
            );
            return Public::new();
        };
        let manifest = self
            .world
            .bucket
            .peek(&keys::manifest(
                parcel.tenant.id,
                parcel.site.id,
                active.release,
            ))
            .expect("the active release has a manifest");
        Manifest::from_bytes(&manifest)
            .expect("a manifest")
            .documents
            .keys()
            .map(|path| {
                let body = self
                    .get(parcel.host.as_str(), path.as_str())
                    .expect("a listed document");
                (path.to_string(), body)
            })
            .collect()
    }
}
