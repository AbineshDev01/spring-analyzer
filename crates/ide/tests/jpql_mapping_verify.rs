use std::{path::Path, sync::Arc};

use base_db::SourceRootKind;
use classfile::{ClassContainer, ClassPath};
use ide::{AnalysisHost, Change, DiagnosticsConfig, FileChange, FileId, FileKind};

struct Dependency;

impl ClassContainer for Dependency {
    fn display_name(&self) -> String {
        "dependency".into()
    }
    fn path(&self) -> &Path {
        Path::new("/nonexistent/jpa-dependency.jar")
    }
    fn class_names(&self) -> Vec<String> {
        vec!["dep/Profile".into()]
    }
    fn read_class(&self, name: &str) -> Option<Vec<u8>> {
        if name != "dep/Profile" {
            return None;
        }
        let mut out = vec![0xca, 0xfe, 0xba, 0xbe, 0, 0, 0, 52, 0, 11];
        for (index, text) in [
            "dep/Profile",
            "java/lang/Object",
            "storage",
            "J",
            "getDisplayName",
            "()Ljava/lang/String;",
            "RuntimeVisibleAnnotations",
            "Ljakarta/persistence/Entity;",
        ]
        .iter()
        .enumerate()
        {
            out.push(1);
            out.extend((text.len() as u16).to_be_bytes());
            out.extend(text.as_bytes());
            if index < 2 {
                out.extend([7, 0, if index == 0 { 1 } else { 3 }]);
            }
        }
        out.extend([0, 1, 0, 2, 0, 4, 0, 0]); // public class, superclass, interfaces
        out.extend([0, 1, 0, 2, 0, 5, 0, 6, 0, 0]); // private long storage
        out.extend([0, 1, 0, 1, 0, 7, 0, 8, 0, 0]); // public getter
        out.extend([0, 1, 0, 9, 0, 0, 0, 6, 0, 1, 0, 10, 0, 0]);
        Some(out)
    }
}

fn check(source: &str, cases: &[(&str, Option<&str>)], dependency: bool) {
    let mut source = format!("package app;\n{source}\nclass Queries {{\n");
    for (query, _) in cases {
        source.push_str(&format!(
            "void q{}(jakarta.persistence.EntityManager em) {{ em.createQuery(\"{query}\"); }}\n",
            source.len()
        ));
    }
    source.push('}');
    let files = [
        ("/app/Queries.java", source.as_str()),
        ("/java/lang/String.java", "package java.lang; public final class String {}"),
        ("/jakarta/persistence/Entity.java", "package jakarta.persistence; public @interface Entity {}"),
        ("/jakarta/persistence/Id.java", "package jakarta.persistence; public @interface Id {}"),
        ("/jakarta/persistence/ManyToOne.java", "package jakarta.persistence; public @interface ManyToOne { Class targetEntity(); }"),
        ("/jakarta/persistence/OneToMany.java", "package jakarta.persistence; public @interface OneToMany { Class targetEntity(); }"),
        ("/jakarta/persistence/ElementCollection.java", "package jakarta.persistence; public @interface ElementCollection { Class targetClass(); }"),
        ("/example/ManyToOne.java", "package example; public @interface ManyToOne { Class targetEntity(); }"),
        ("/jakarta/persistence/EntityManager.java", "package jakarta.persistence; public interface EntityManager { Object createQuery(String query); }"),
    ];
    let mut host = AnalysisHost::new();
    host.apply_change(Change {
        files: files
            .into_iter()
            .enumerate()
            .map(|(index, (path, text))| {
                (
                    FileId(index as u32),
                    Some(FileChange::at_path(
                        path,
                        text.into(),
                        FileKind::Workspace {
                            module: None,
                            root: SourceRootKind::Main,
                        },
                    )),
                )
            })
            .collect(),
        class_path: dependency.then(|| Arc::new(ClassPath::build(vec![Arc::new(Dependency)]))),
        ..Change::default()
    });
    let diagnostics = host
        .analysis()
        .diagnostics(FileId(0), &DiagnosticsConfig::default())
        .unwrap();
    for (query, expected) in cases {
        let start = source.find(query).unwrap();
        let actual: Vec<_> = diagnostics
            .iter()
            .filter(|item| {
                item.message.starts_with("JPQL:")
                    && (start..start + query.len()).contains(&usize::from(item.range.start()))
            })
            .collect();
        match expected {
            None => assert!(actual.is_empty(), "{query}: {actual:?}"),
            Some(message) => assert!(
                actual.len() == 1 && actual[0].message.contains(message),
                "{query}: {actual:?}"
            ),
        }
    }
}

#[test]
fn dependency_associations_do_not_claim_complete_mapping() {
    check(
        "@jakarta.persistence.Entity class Account { @jakarta.persistence.Id long id; dep.Profile profile; }\n@jakarta.persistence.Entity class Derived extends dep.Profile { long local; }",
        &[
            ("select a.profile.displayName from Account a", None),
            ("select p.displayName from Account a join a.profile p", None),
            ("select a.profile.storage from Account a where a.profile.storage = 'text'", None),
            ("select a.missing from Account a join a.profile p", Some("unknown persistent attribute `missing`")),
            ("select a.profile.displayName from Account a where a.missing = 1", Some("unknown persistent attribute `missing`")),
            ("select displayName from Account a join a.profile p", None),
            ("select a.id from Account a where a.id = 'text'", Some("cannot compare")),
            ("select d.displayName from Derived d", None),
            ("select d.local from Derived d where d.local = 'text'", Some("cannot compare")),
            ("select p.displayName from Profile p", None),
            ("select p.displayName from dep.Profile p", None),
            ("select p.displayName from Account a join Profile p on a.id = 1", None),
        ],
        true,
    );
}

#[test]
fn association_overrides_resolve_source_class_literals() {
    check(
        r#"interface Party {}
        class Customer implements Party { String name; }
        class RawCollection {}
        @jakarta.persistence.Entity class Account {
            @jakarta.persistence.Id long id;
            @jakarta.persistence.ManyToOne(targetEntity = Customer.class) Party customer;
            @jakarta.persistence.OneToMany(targetEntity = Customer.class) RawCollection customers;
            @jakarta.persistence.ElementCollection(targetClass = Customer.class) RawCollection elements;
            @jakarta.persistence.ManyToOne(targetEntity = Missing.class) Party unresolved;
            @example.ManyToOne(targetEntity = Customer.class) Party unrelated;
        }
        @jakarta.persistence.Entity class PropertyAccount {
            @jakarta.persistence.Id public long getId() { return 0; }
            @jakarta.persistence.ManyToOne(targetEntity = Customer.class) public Party getPreferred() { return null; }
        }"#,
        &[
            ("select a.customer.name from Account a", None),
            ("select c.name from Account a join a.customers c", None),
            ("select e.name from Account a join a.elements e", None),
            ("select a.unresolved.name from Account a", None),
            (
                "select a.unrelated.name from Account a",
                Some("unknown persistent attribute `name`"),
            ),
            (
                "select a.customer.typo from Account a",
                Some("unknown persistent attribute `typo`"),
            ),
            ("select a.preferred.name from PropertyAccount a", None),
        ],
        false,
    );
}
