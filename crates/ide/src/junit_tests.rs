//! JUnit 测试入口。
//!
//! 客户端（neotest 适配器、行侧图标）要枚举测试类和测试方法的位置。这里只认
//! 测试源码根里的类：方法上有 `Test` / `ParameterizedTest` / `RepeatedTest` /
//! `TestFactory` / `TestTemplate`（简单名匹配，JUnit 4 的 `org.junit.Test` 也算），
//! `@Nested` 内部类递归展开（二进制名 `Outer$Inner`）。
//!
//! 只做语法检查：注解在不在、方法叫什么。方法能不能跑由 JUnit Platform 运行时
//! 决定，客户端拿到 `--select-class` / `--select-method` 需要的名字和位置即可。

use std::sync::Arc;

use base_db::{workspace, Db, FileId, FileKind, ModuleId, SourceRootKind};
use syntax::{
    ast::{self, AstNode},
    TextRange,
};

use crate::endpoints::annotations;

/// 一个测试方法（名字范围给行侧图标和 neotest 位置）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JunitTestMethod {
    pub range: TextRange,
    pub name: String,
}

/// 一个测试类：至少有一个测试方法。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JunitTestClass {
    pub file_id: FileId,
    /// 类名标识符的范围
    pub range: TextRange,
    /// 二进制名（嵌套类用 `$`），`--select-class` 直接用
    pub binary_name: String,
    /// 所在模块（Maven 的 artifactId）
    pub module: String,
    pub module_id: ModuleId,
    pub methods: Vec<JunitTestMethod>,
}

fn is_test_annotation(name: &str) -> bool {
    matches!(
        name,
        "Test" | "ParameterizedTest" | "RepeatedTest" | "TestFactory" | "TestTemplate"
    )
}

/// 类体里直接声明的测试方法。
fn test_methods(body: &ast::ClassBody) -> Vec<JunitTestMethod> {
    let mut res = Vec::new();
    for member in body.members() {
        let ast::Member::MethodDecl(method) = member else {
            continue;
        };
        let annotated = annotations(method.syntax())
            .iter()
            .any(|(name, _)| is_test_annotation(name));
        if !annotated {
            continue;
        }
        if let Some(name) = method.name() {
            res.push(JunitTestMethod {
                range: name.syntax().text_range(),
                name: name.text().to_string(),
            });
        }
    }
    res
}

/// 一个类（可能嵌套）的测试方法；没有就跳过。`parent` 是外部类的二进制名
/// （顶层传 `None`）。
fn collect_class(
    decl: &ast::TypeDecl,
    file_id: FileId,
    parent: Option<&str>,
    package: &str,
    module: String,
    module_id: ModuleId,
    out: &mut Vec<JunitTestClass>,
) {
    let ast::TypeDecl::ClassDecl(_) = decl else {
        return;
    };
    let (Some(name), Some(body)) = (decl.name(), decl.body()) else {
        return;
    };
    let binary = match parent {
        // 顶层：包名用 `.` 连
        None if package.is_empty() => name.text().to_string(),
        None => format!("{package}.{}", name.text()),
        // 嵌套类：`$` 连
        Some(parent) => format!("{parent}${}", name.text()),
    };
    let methods = test_methods(&body);
    if !methods.is_empty() {
        out.push(JunitTestClass {
            file_id,
            range: name.syntax().text_range(),
            binary_name: binary.clone(),
            module: module.clone(),
            module_id,
            methods,
        });
    }
    // @Nested 内部类：只有标了注解的才递归（没标 @Nested 的内部类 JUnit 不会跑）
    for member in body.members() {
        let ast::Member::ClassDecl(nested) = member else {
            continue;
        };
        let is_nested = annotations(nested.syntax())
            .iter()
            .any(|(name, _)| name == "Nested");
        if is_nested {
            let nested =
                ast::TypeDecl::cast(nested.syntax().to_owned()).expect("ClassDecl is a TypeDecl");
            collect_class(
                &nested,
                file_id,
                Some(&binary),
                package,
                module.clone(),
                module_id,
                out,
            );
        }
    }
}

/// 工程里全部测试类，按二进制名排序。
#[salsa::tracked]
pub(crate) fn junit_tests(db: &dyn Db) -> Arc<Vec<JunitTestClass>> {
    let project = workspace(db).project(db);
    let files = workspace(db).files(db);
    let workspace_files = files.workspace_files();
    let mut res = Vec::new();
    for &(file_id, file) in &workspace_files {
        db.unwind_if_revision_cancelled();
        let module_id = match files.get(file_id).map(|entry| entry.kind) {
            Some(FileKind::Workspace {
                module: Some(module),
                root: SourceRootKind::Test,
            }) => module,
            _ => continue,
        };
        let text: &str = file.text(db);
        if !text.contains("@") {
            continue;
        }
        let tree = base_db::parse(db, file).tree();
        let package: String = tree
            .package()
            .and_then(|p| p.name())
            .map_or_else(String::new, |name| name.segments().join("."));
        let module = project.module(module_id).name.clone();
        for decl in tree.type_decls() {
            collect_class(
                &decl,
                file_id,
                None,
                &package,
                module.clone(),
                module_id,
                &mut res,
            );
        }
    }
    res.sort_by(|a, b| a.binary_name.cmp(&b.binary_name));
    Arc::new(res)
}

#[cfg(test)]
mod tests {
    use base_db::{salsa::Setter, FileEntry, FileKind, FileSet, ModuleData, SourceRootKind};

    use super::*;

    fn fixture(text: &str) -> test_fixture::Fixture {
        let mut fx = test_fixture::fixture(text);
        let mut set = FileSet::default();
        for file in &fx.files {
            let kind = if file.path.contains("/test/") {
                FileKind::Workspace {
                    module: Some(ModuleId(0)),
                    root: SourceRootKind::Test,
                }
            } else {
                FileKind::Workspace {
                    module: Some(ModuleId(0)),
                    root: SourceRootKind::Main,
                }
            };
            set.insert(
                file.file_id,
                FileEntry {
                    source: file.source,
                    kind,
                },
            );
        }
        workspace(&fx.db).set_files(&mut fx.db).to(Arc::new(set));
        let module = ModuleData {
            name: "app".to_owned(),
            root: "/app".into(),
            source_roots: Vec::new(),
            language_level: Some(17),
            test_language_level: None,
            api_release: None,
            preview: false,
            dependencies: Vec::new(),
            output_dirs: Vec::new(),
            encoding: None,
            transitive_dependencies: true,
        };
        let project = base_db::ProjectGraph {
            modules: vec![module],
            libraries: Vec::new(),
            jdk: None,
        };
        workspace(&fx.db)
            .set_project(&mut fx.db)
            .to(Arc::new(project));
        fx
    }

    fn classes(db: &dyn Db) -> Vec<String> {
        junit_tests(db)
            .iter()
            .map(|c| c.binary_name.clone())
            .collect()
    }

    #[test]
    fn finds_annotated_methods_in_test_roots() {
        let fx = fixture(
            r#"
//- /test/demo/FooTests.java
package demo;
import org.junit.jupiter.api.Test;
class FooTests {
    @Test
    void checks() {}
    void notAnnotated() {}
    @org.junit.jupiter.params.ParameterizedTest
    void parameterized(int x) {}
}
//- /main/demo/App.java
package demo;
class App {
    @org.junit.Test
    void mainRootTest() {}
}
"#,
        );
        assert_eq!(classes(&fx.db), vec!["demo.FooTests"]);
        let found = junit_tests(&fx.db);
        let method_names: Vec<&str> = found[0].methods.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(method_names, vec!["checks", "parameterized"]);
        assert_eq!(found[0].module, "app");
    }

    /// JUnit 4 的 `org.junit.Test`（限定名）也算。
    #[test]
    fn junit4_qualified_test_counts() {
        let fx = fixture(
            "//- /test/demo/OldTest.java\npackage demo;\nclass OldTest {\n    @org.junit.Test\n    public void old() {}\n}\n",
        );
        assert_eq!(classes(&fx.db), vec!["demo.OldTest"]);
    }

    /// `@Nested` 内部类递归，二进制名用 `$`；没标 `@Nested` 的不展开。
    #[test]
    fn nested_classes_use_dollar_names() {
        let fx = fixture(
            r#"
//- /test/demo/NestedTests.java
package demo;
import org.junit.jupiter.api.Nested;
import org.junit.jupiter.api.Test;
class NestedTests {
    @Test
    void outer() {}
    @Nested
    class Inner {
        @Test
        void inner() {}
        @Nested
        class Deeper {
            @Test
            void deepest() {}
        }
    }
    class NotNested {
        @Test
        void hidden() {}
    }
}
"#,
        );
        assert_eq!(
            classes(&fx.db),
            vec![
                "demo.NestedTests",
                "demo.NestedTests$Inner",
                "demo.NestedTests$Inner$Deeper"
            ]
        );
        let found = junit_tests(&fx.db);
        let deeper = found
            .iter()
            .find(|c| c.binary_name.ends_with("Deeper"))
            .unwrap();
        assert_eq!(deeper.methods.len(), 1);
        assert_eq!(deeper.methods[0].name, "deepest");
    }

    /// 只有生命周期注解（@BeforeEach 等）的类不算测试类。
    #[test]
    fn lifecycle_only_class_is_not_a_test_class() {
        let fx = fixture(
            "//- /test/demo/Setup.java\npackage demo;\nimport org.junit.jupiter.api.BeforeEach;\nclass Setup {\n    @BeforeEach\n    void setUp() {}\n}\n",
        );
        assert!(classes(&fx.db).is_empty());
    }
}
