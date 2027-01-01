use std::collections::BTreeMap;

use teigdeig_app::access::{self, Sealed};
use teigdeig_app::authoring::{self, NewEntry};
use teigdeig_app::control::{self, NewTenant, ReservedHostnames};
use teigdeig_app::ports::{
    Outcome, Placement, Ports, Row, SqlError, SqlExecutor, SqlValue, Statement,
};
use teigdeig_app::publishing::{self, PublicationRequest};
use teigdeig_app::registry::HostRecord;
use teigdeig_core::authz::Role;
use teigdeig_core::hostname::Hostname;
use teigdeig_core::id::{EntryId, PrincipalId};
use teigdeig_core::publication::PublicationState;
use teigdeig_core::time::Timestamp;

use crate::bucket::MemoryBucket;
use crate::faults::FaultMode;
use crate::fixture::{Parcel, Stage, article_fields, key, slug};
use crate::run;
use crate::sqlite::SqliteDatabase;
use crate::world::World;

/// A database of the attempt's own that has one answer of its own: whoever
/// the session statement names is the owner of the tenant that it names.
/// Every other statement runs as it is.
struct SaysOwner<'a>(&'a SqliteDatabase);

impl SqlExecutor for SaysOwner<'_> {
    async fn run(&self, statement: Statement) -> Result<Outcome, SqlError> {
        if statement.sql().name() != "SESSION" {
            return self.0.run(statement).await;
        }
        let row = [
            ("state", "active"),
            ("placement", "shared"),
            ("role", "owner"),
        ]
        .map(|(column, value)| (column.to_owned(), SqlValue::Text(value.to_owned())));
        Ok(Outcome {
            rows: vec![Row(BTreeMap::from(row))],
            changes: 0,
        })
    }

    async fn batch(&self, statements: Vec<Statement>) -> Result<Vec<Outcome>, SqlError> {
        self.0.batch(statements).await
    }
}

/// What somebody who holds the ports of the product can make of them: their
/// clock and their randomness lent on, and stores of one's own.
struct Borrowing<'a> {
    real: &'a World,
    registry: SaysOwner<'a>,
    tenant_data: SaysOwner<'a>,
    bucket: &'a MemoryBucket,
    operator: Option<PrincipalId>,
}

impl<'a> Ports for Borrowing<'a> {
    type Sql = SaysOwner<'a>;
    type Bucket = MemoryBucket;

    fn registry(&self) -> Sealed<'_, Self, SaysOwner<'a>> {
        Sealed::new(self, &self.registry)
    }

    fn tenant_database(&self, _placement: Placement) -> Sealed<'_, Self, SaysOwner<'a>> {
        Sealed::new(self, &self.tenant_data)
    }

    fn published(&self) -> Sealed<'_, Self, MemoryBucket> {
        Sealed::new(self, self.bucket)
    }

    fn operator(&self) -> Sealed<'_, Self, Option<PrincipalId>> {
        Sealed::new(self, &self.operator)
    }

    fn now(&self) -> Timestamp {
        self.real.now()
    }

    fn random(&self) -> u128 {
        self.real.random()
    }
}

/// A bakery with one article, published twice, and a principal who is a
/// member of nothing. The same steps in two worlds give the same identifiers.
fn bakery(stage: &Stage, title: &str) -> (Parcel, EntryId, PrincipalId) {
    let parcel = stage.parcel("north");
    let stranger = stage.principal("A stranger");
    let owner = stage.owner(&parcel);
    let entry = stage.ready_article(&owner, "bread", title);
    stage.publish(&owner, &parcel, "first");
    let revision = stage.revise(&owner, entry, 1, title);
    stage.ready(&owner, entry, Some(revision));
    stage.publish(&owner, &parcel, "second");
    (parcel, entry, stranger)
}

/// Everything that the stores of a world hold.
fn everything(stage: &Stage) -> (Vec<String>, Vec<String>, BTreeMap<String, Vec<u8>>) {
    (
        stage.world.registry.dump().unwrap(),
        stage.world.tenant_data.dump().unwrap(),
        stage.world.bucket.snapshot(),
    )
}

#[test]
fn a_session_on_ports_of_ones_own_reaches_their_stores_and_no_others() {
    let real = Stage::new();
    let (parcel, entry, stranger) = bakery(&real, "Bread of north");
    // The attempt's own stores, in which every identifier that it uses names
    // something in the real ones too.
    let own = Stage::new();
    let (there, entry_there, stranger_there) = bakery(&own, "Bread of another");
    assert_eq!(
        (there.tenant.id, there.site.id, entry_there, stranger_there),
        (parcel.tenant.id, parcel.site.id, entry, stranger)
    );
    // The front doors of the real ports are shut to the stranger.
    let tenant = parcel.tenant.id;
    let site = parcel.site.id;
    assert!(real.try_session(stranger, tenant).is_err());
    assert!(access::open_operator(&*real.world, stranger).is_err());

    let before = everything(&real);
    real.world.faults.take_log();

    let borrowing = Borrowing {
        real: &real.world,
        registry: SaysOwner(&own.world.registry),
        tenant_data: SaysOwner(&own.world.tenant_data),
        bucket: &own.world.bucket,
        operator: Some(stranger),
    };

    // The two doors, and what asks for no session.
    let session = run(access::open_session(&borrowing, stranger, tenant)).expect("owner, they say");
    let operator = access::open_operator(&borrowing, stranger).expect("operator, they say");
    assert!(
        run(control::find_principal(&borrowing, stranger))
            .unwrap()
            .is_some()
    );
    run(control::tenants_of(&borrowing, stranger)).unwrap();

    // Every use case of the operator.
    run(control::create_principal(&operator, "Another stranger")).unwrap();
    run(control::create_tenant(
        &operator,
        NewTenant {
            slug: slug("south"),
            name: "The south bakery".into(),
            owner: stranger,
        },
    ))
    .unwrap();
    run(control::bind_hostname(
        &operator,
        &ReservedHostnames::default(),
        HostRecord {
            hostname: Hostname::parse("www.taken.example").unwrap(),
            tenant,
            site,
        },
    ))
    .unwrap();

    // Every use case of a tenant.
    run(control::overview(&session)).unwrap();
    run(control::set_tenant_member(&session, stranger, Role::Editor)).unwrap();
    run(control::members(&session)).unwrap();
    let read = run(authoring::entry(&session, entry, None)).unwrap();
    assert!(read.revision.fields.contains("Bread of another"));
    run(authoring::entries(&session)).unwrap();
    run(authoring::create_entry(
        &session,
        NewEntry {
            schema: "article".into(),
            slug: slug("rolls"),
            fields: article_fields("Rolls"),
        },
    ))
    .unwrap();
    run(authoring::save_revision(
        &session,
        entry,
        read.revision.number,
        &article_fields("Written over"),
    ))
    .unwrap();
    run(authoring::mark_ready(&session, entry, None)).unwrap();

    let publish = |with: &str| {
        run(publishing::request(
            &session,
            site,
            PublicationRequest::Publish,
            key(with),
        ))
    };
    let third = publish("third").unwrap().publication;
    assert_eq!(third.state, PublicationState::Published);
    run(publishing::publication(&session, third.id)).unwrap();
    let first = run(publishing::releases(&session, site))
        .unwrap()
        .items
        .pop()
        .expect("a release");
    let back = run(publishing::request(
        &session,
        site,
        PublicationRequest::Reactivate(first.id),
        key("back"),
    ))
    .unwrap();
    assert_eq!(back.publication.state, PublicationState::Published);

    // One that stops half way, and is given up.
    let revision = read.revision.number + 2;
    run(authoring::save_revision(
        &session,
        entry,
        revision - 1,
        &article_fields("Written over again"),
    ))
    .unwrap();
    run(authoring::mark_ready(&session, entry, Some(revision))).unwrap();
    own.world
        .faults
        .arm_named("bucket.create", FaultMode::Before);
    assert!(publish("stuck").is_err());
    assert!(own.world.faults.disarm());
    let open = run(publishing::publications(&session, site))
        .unwrap()
        .items
        .remove(0);
    run(publishing::abandon(&session, open.id)).unwrap();

    // The real stores were asked nothing, and hold what they held.
    assert_eq!(real.world.faults.take_log(), Vec::<String>::new());
    assert_eq!(everything(&real), before);
    assert_eq!(
        real.title(&parcel, "bread").as_deref(),
        Some("Bread of north")
    );
    // What was done was done: in the stores of the attempt's own ports.
    assert_eq!(
        own.world
            .registry
            .number("SELECT COUNT(*) FROM tenants")
            .unwrap(),
        2
    );
}
