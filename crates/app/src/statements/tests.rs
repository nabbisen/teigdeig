use super::{ALL, Scope, Sql};

const REGISTRY_TABLES: [&str; 5] = ["principals", "tenants", "sites", "memberships", "hostnames"];
const TENANT_TABLES: [&str; 5] = [
    "entries",
    "revisions",
    "publications",
    "publication_inputs",
    "releases",
];

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
        .filter(|word| !word.is_empty())
}

fn of(scope: Scope) -> impl Iterator<Item = &'static Sql> {
    ALL.iter().copied().filter(move |sql| sql.scope() == scope)
}

#[test]
fn every_statement_has_its_own_name() {
    let mut names: Vec<_> = ALL.iter().map(|sql| sql.name()).collect();
    names.sort_unstable();
    let count = names.len();
    names.dedup();
    assert_eq!(names.len(), count);
    assert!(count >= 30, "the catalogue lists every statement: {count}");
}

#[test]
fn a_statement_names_tables_of_its_own_database_only() {
    for sql in ALL {
        let (own, other) = match sql.scope() {
            Scope::Registry => (REGISTRY_TABLES, TENANT_TABLES),
            Scope::TenantData => (TENANT_TABLES, REGISTRY_TABLES),
        };
        assert!(
            words(sql.text()).any(|word| own.contains(&word)),
            "{} names no table",
            sql.name()
        );
        for word in words(sql.text()) {
            assert!(
                !other.contains(&word),
                "{} names {word} of the other database",
                sql.name()
            );
        }
    }
}

/// A statement taken apart at its parentheses: the statement itself and
/// every part in parentheses, each without what is nested inside it. A
/// query and its conditions are one such part.
fn parts(text: &str) -> Vec<String> {
    let mut finished = Vec::new();
    let mut open = vec![String::new()];
    for character in text.chars() {
        match character {
            '(' => open.push(String::new()),
            ')' => {
                finished.push(open.pop().expect("a parenthesis that was opened"));
                open.last_mut().expect("an outer part").push_str(" () ");
            }
            ',' => open.last_mut().expect("a part").push(' '),
            other => open.last_mut().expect("a part").push(other),
        }
    }
    assert_eq!(open.len(), 1, "the parentheses of {text:?} do not close");
    finished.extend(open);
    finished
}

/// The tables that a part of a statement reads or changes, each with the
/// name that the part calls it by.
fn tables_of(part: &str) -> Vec<(&str, &str)> {
    let tokens: Vec<&str> = part.split_whitespace().collect();
    let mut found = Vec::new();
    for (at, token) in tokens.iter().enumerate() {
        if !matches!(*token, "FROM" | "JOIN" | "UPDATE") {
            continue;
        }
        let table = tokens.get(at + 1).copied().expect("a table");
        let called = match tokens.get(at + 2) {
            Some(&"AS") => tokens.get(at + 3).copied().expect("a name after AS"),
            _ => table,
        };
        found.push((table, called));
    }
    found
}

/// Rule 2 of the catalogue. For every table that a statement on tenant data
/// reads or changes, the very query that names the table has the condition
/// that the row belongs to the tenant `?1` — as a condition of its own, not
/// inside a group and not beside an OR, either of which could let it pass
/// for another row.
#[test]
fn a_statement_on_tenant_data_binds_the_tenant_for_every_table() {
    let mut tables = 0;
    for sql in of(Scope::TenantData) {
        for part in parts(sql.text()) {
            let named = tables_of(&part);
            if named.is_empty() {
                continue;
            }
            let tokens: Vec<&str> = part.split_whitespace().collect();
            assert!(
                !tokens.contains(&"OR"),
                "{}: a query that names a table has an OR beside its conditions",
                sql.name()
            );
            for (table, called) in named {
                assert!(
                    TENANT_TABLES.contains(&table),
                    "{} reads {table}, which is no table of the tenant data",
                    sql.name()
                );
                let column = if called == table {
                    "tenant_id".to_owned()
                } else {
                    format!("{called}.tenant_id")
                };
                assert!(
                    tokens
                        .windows(3)
                        .any(|window| window == [column.as_str(), "=", "?1"]),
                    "{} names {table} without the condition {column} = ?1 in the same query",
                    sql.name()
                );
                tables += 1;
            }
        }
    }
    assert!(
        tables >= 25,
        "the test found {tables} tables: it does not read the statements"
    );
}

#[test]
fn the_rule_of_the_tenant_finds_what_breaks_it() {
    // The helpers of the test above, tried on statements that break the
    // rule: a test that cannot fail proves nothing.
    let bound = |text: &str| {
        parts(text).iter().all(|part| {
            let tokens: Vec<&str> = part.split_whitespace().collect();
            let named = tables_of(part);
            (named.is_empty() || !tokens.contains(&"OR"))
                && named.iter().all(|(table, called)| {
                    let column = if called == table {
                        "tenant_id".to_owned()
                    } else {
                        format!("{called}.tenant_id")
                    };
                    tokens
                        .windows(3)
                        .any(|window| window == [column.as_str(), "=", "?1"])
                })
        })
    };
    assert!(bound(
        "SELECT id FROM entries WHERE tenant_id = ?1 AND id = ?2"
    ));
    assert!(!bound("SELECT id FROM entries WHERE id = ?2"));
    assert!(!bound("SELECT id FROM entries WHERE tenant_id = ?2"));
    assert!(!bound("SELECT id FROM entries WHERE tenant_id = ?12"));
    assert!(!bound(
        "SELECT id FROM entries WHERE tenant_id = ?1 OR id = ?2"
    ));
    assert!(!bound(
        "SELECT id FROM entries WHERE (tenant_id = ?1 AND id = ?2)"
    ));
    // The condition of an outer query does not cover a table of an inner one.
    assert!(!bound(
        "SELECT id FROM entries WHERE tenant_id = ?1 AND EXISTS (SELECT 1 FROM revisions)"
    ));
    // Each name of a join needs its own condition.
    assert!(!bound(
        "SELECT r.fields FROM publication_inputs AS i JOIN revisions AS r \
         ON r.entry_id = i.entry_id WHERE i.tenant_id = ?1"
    ));
    assert!(bound(
        "SELECT r.fields FROM publication_inputs AS i JOIN revisions AS r \
         ON r.entry_id = i.entry_id WHERE i.tenant_id = ?1 AND r.tenant_id = ?1"
    ));
}

#[test]
fn an_insert_into_tenant_data_writes_the_bound_tenant_and_no_other() {
    let mut inserts = 0;
    for sql in of(Scope::TenantData).filter(|sql| sql.text().starts_with("INSERT ")) {
        let (_, after_table) = sql.text().split_once(" (").expect("a column list");
        assert!(
            after_table.starts_with("tenant_id, "),
            "{} must list tenant_id first",
            sql.name()
        );
        let values = sql.text().find(" VALUES (").map(|at| (at, " VALUES ("));
        let select = sql.text().find(" SELECT ").map(|at| (at, " SELECT "));
        let (at, keyword) = [values, select]
            .into_iter()
            .flatten()
            .min()
            .expect("a source");
        let source = sql.text().get(at + keyword.len()..).expect("in range");
        assert!(
            source.starts_with("?1, "),
            "{} must write ?1 as tenant_id",
            sql.name()
        );
        inserts += 1;
    }
    assert!(inserts >= 5, "{inserts}");
}

#[test]
fn a_statement_on_tenant_data_never_compares_a_tenant_with_another_parameter() {
    // `tenant_id = ?2` would let a caller choose the tenant.
    for sql in of(Scope::TenantData) {
        for (at, _) in sql.text().match_indices("tenant_id = ?") {
            let number: String = sql
                .text()
                .get(at + "tenant_id = ?".len()..)
                .expect("in range")
                .chars()
                .take_while(char::is_ascii_digit)
                .collect();
            assert_eq!(
                number,
                "1",
                "{} compares tenant_id with the parameter ?{number}",
                sql.name()
            );
        }
    }
}

/// Rule 4 of the catalogue: no statement returns rows without a bound.
#[test]
fn a_statement_that_returns_rows_returns_a_bounded_number_of_them() {
    // Statements that name one row by its key, or count.
    let one_row = [
        "PRINCIPAL",
        "TENANT_BY_SLUG",
        "TENANT",
        "SESSION",
        "SITE",
        "HOSTNAME",
        "ENTRY",
        "REVISION",
        "PUBLICATION",
        "PUBLICATION_BY_KEY",
        "OPEN_PUBLICATION",
        "INPUT_TOTALS",
        "RELEASE",
    ];
    let mut limited = 0;
    for sql in ALL.iter().filter(|sql| sql.text().starts_with("SELECT ")) {
        if one_row.contains(&sql.name()) {
            assert!(!sql.text().contains(" LIMIT "), "{}", sql.name());
            continue;
        }
        let (_, limit) = sql
            .text()
            .rsplit_once(" LIMIT ?")
            .unwrap_or_else(|| panic!("{} returns rows without a limit", sql.name()));
        assert!(
            !limit.is_empty() && limit.chars().all(|digit| digit.is_ascii_digit()),
            "{} must end with its limit",
            sql.name()
        );
        limited += 1;
    }
    assert!(limited >= 8, "{limited}");
}

#[test]
fn no_statement_is_more_than_one_statement() {
    for sql in ALL {
        assert!(!sql.text().contains(';'), "{}", sql.name());
        assert!(!sql.text().contains("--"), "{}", sql.name());
    }
}

#[test]
fn nothing_is_ever_deleted_yet() {
    // 0.1.0 deletes nothing. The first statement that deletes comes with
    // the design of retention and removal, and with a change to this test.
    for sql in ALL {
        assert!(!sql.text().starts_with("DELETE "), "{}", sql.name());
    }
}
