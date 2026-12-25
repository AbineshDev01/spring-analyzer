//! Spring Boot 运行入口。
//!
//! 客户端做 IntelliJ 风格的运行配置时要知道工程里有哪些能直接启动的主类。这里只认
//! 依赖了 `org.springframework.boot:spring-boot` 的模块（模块的依赖是构建工具解析出的
//! 传递闭包，所以通过 starter 间接引入也算）的主源码根里、自己声明了
//! `public static void main(String[])` 的顶层类。`String[]` 和 `String...` 都行，
//! `java.lang.String` 这种限定名也算。测试源码根里的主类不返回（测试由构建工具跑）。
//!
//! 只做语法检查，不查类路径上是否真的有 Boot：模块依赖已经说明了这一点。

use std::sync::Arc;

use base_db::{workspace, Db, DependencyTarget, FileId, FileKind, ModuleId, Scope, SourceRootKind};
use syntax::{
    ast::{self, AstNode},
    SyntaxKind, TextRange,
};

use crate::endpoints::annotations;

/// 一个可以交给 `java` 启动的主类。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BootMainClass {
    pub file_id: FileId,
    /// 类名标识符的范围（跳转用）
    pub range: TextRange,
    /// `main` 方法名标识符的范围（行侧图标用，IntelliJ 把运行图标放在 main 上）
    pub main_method_range: TextRange,
    /// 二进制名，如 `com.example.DemoApplication`
    pub binary_name: String,
    /// 所在模块（Maven 的 artifactId）
    pub module: String,
    /// 模块编号，客户端按模块问类路径时用
    pub module_id: ModuleId,
    /// 类上有没有 `@SpringBootApplication`（简单名匹配；只用来排序和展示）
    pub spring_boot_application: bool,
}

/// 类路径上有没有 `org.springframework.boot:spring-boot` 本体（starter 会把它带进来）。
fn is_spring_boot_library(name: &str) -> bool {
    matches!(
        name.rsplit_once(':'),
        Some(("org.springframework.boot:spring-boot", _))
    )
}

/// `public static void main(String[])`：`java` 启动器能调用的入口方法。
fn is_main_method(method: &ast::MethodDecl) -> bool {
    let Some(mods) = method.modifier_list() else {
        return false;
    };
    if !mods.has(SyntaxKind::PUBLIC_KW) || !mods.has(SyntaxKind::STATIC_KW) {
        return false;
    }
    // 泛型方法不算入口
    if method.type_param_list().is_some() {
        return false;
    }
    if method.name().is_none_or(|n| n.text() != "main") {
        return false;
    }
    let returns_void = matches!(
        method.return_type(),
        Some(ast::Type::PrimitiveType(t))
            if t.keyword().is_some_and(|k| k.kind() == SyntaxKind::VOID_KW)
    );
    if !returns_void {
        return false;
    }
    let Some(params) = method.param_list() else {
        return false;
    };
    let params: Vec<_> = params.params().collect();
    if params.len() != 1 {
        return false;
    }
    let param = &params[0];
    let is_string = |ty: &ast::Type| matches!(ty, ast::Type::ClassType(c) if c.name_ref().is_some_and(|n| n.text() == "String"));
    match param.ty() {
        // `String[] args`
        Some(ast::Type::ArrayType(array)) => {
            matches!(array.element(), Some(ty) if is_string(&ty))
        }
        // `String... args`
        Some(ty) => param.is_varargs() && is_string(&ty),
        None => false,
    }
}

/// Spring Boot 模块里的全部主类，`@SpringBootApplication` 的排前面，其余按二进制名。
#[salsa::tracked]
pub(crate) fn boot_main_classes(db: &dyn Db) -> Arc<Vec<BootMainClass>> {
    let project = workspace(db).project(db);
    let boot_modules: Vec<bool> = project
        .modules
        .iter()
        .map(|module| {
            module.dependencies.iter().any(|dep| match dep.target {
                DependencyTarget::Library(id) => {
                    dep.scope != Scope::Test && is_spring_boot_library(&project.library(id).name)
                }
                _ => false,
            })
        })
        .collect();
    let files = workspace(db).files(db);
    let workspace_files = files.workspace_files();
    let mut res = Vec::new();
    for &(file_id, file) in &workspace_files {
        db.unwind_if_revision_cancelled();
        let (module_id, is_main_root) = match files.get(file_id).map(|entry| entry.kind) {
            Some(FileKind::Workspace {
                module: Some(module),
                root,
            }) => (module, root == SourceRootKind::Main),
            _ => continue,
        };
        if !is_main_root || !boot_modules[module_id.0 as usize] {
            continue;
        }
        let text: &str = file.text(db);
        if !text.contains("main") {
            continue;
        }
        let tree = base_db::parse(db, file).tree();
        let package: String = tree
            .package()
            .and_then(|p| p.name())
            .map_or_else(String::new, |name| name.segments().join("."));
        for decl in tree.type_decls() {
            let ast::TypeDecl::ClassDecl(_) = decl else {
                continue;
            };
            let (Some(name), Some(body)) = (decl.name(), decl.body()) else {
                continue;
            };
            let Some(main_method) = body.members().find_map(|member| match member {
                ast::Member::MethodDecl(method) if is_main_method(&method) => Some(method),
                _ => None,
            }) else {
                continue;
            };
            let Some(main_name) = main_method.name() else {
                continue;
            };
            let spring_boot_application = annotations(decl.syntax())
                .iter()
                .any(|(name, _)| name == "SpringBootApplication");
            let binary_name = if package.is_empty() {
                name.text().to_string()
            } else {
                format!("{package}.{}", name.text())
            };
            res.push(BootMainClass {
                file_id,
                range: name.syntax().text_range(),
                main_method_range: main_name.syntax().text_range(),
                binary_name,
                module: project.module(module_id).name.clone(),
                module_id,
                spring_boot_application,
            });
        }
    }
    res.sort_by(|a, b| {
        b.spring_boot_application
            .cmp(&a.spring_boot_application)
            .then_with(|| a.binary_name.cmp(&b.binary_name))
    });
    Arc::new(res)
}

#[cfg(test)]
mod tests {
    use base_db::{salsa::Setter, FileEntry, FileSet, LibraryData, LibraryId, ModuleData};

    use super::*;

    /// 建两个模块：模块 0 依赖 `libraries`，模块 1 没有依赖。文件按 `boot_files`
    /// 分给模块 0，其余给模块 1。
    fn fixture_with_modules(
        text: &str,
        boot_files: &[&str],
        dependencies: Vec<base_db::Dependency>,
        libraries: Vec<LibraryData>,
    ) -> test_fixture::Fixture {
        let mut fx = test_fixture::fixture(text);
        let mut set = FileSet::default();
        for file in &fx.files {
            let kind = if boot_files.contains(&file.path.as_str()) {
                FileKind::Workspace {
                    module: Some(ModuleId(0)),
                    root: SourceRootKind::Main,
                }
            } else {
                FileKind::Workspace {
                    module: Some(ModuleId(1)),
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
        let module = |name: &str, deps: Vec<base_db::Dependency>| ModuleData {
            name: name.to_owned(),
            root: format!("/{name}").into(),
            source_roots: Vec::new(),
            language_level: Some(17),
            test_language_level: None,
            api_release: None,
            preview: false,
            dependencies: deps,
            output_dirs: Vec::new(),
            encoding: None,
            transitive_dependencies: true,
        };
        let project = base_db::ProjectGraph {
            modules: vec![
                module("boot-app", dependencies),
                module("plain", Vec::new()),
            ],
            libraries,
            jdk: None,
        };
        workspace(&fx.db)
            .set_project(&mut fx.db)
            .to(Arc::new(project));
        fx
    }

    fn boot_lib() -> LibraryData {
        LibraryData {
            name: "org.springframework.boot:spring-boot:3.4.5".to_owned(),
            jar: "/m2/spring-boot-3.4.5.jar".into(),
            sources: None,
        }
    }

    fn compile_dep(id: u32) -> base_db::Dependency {
        base_db::Dependency {
            target: DependencyTarget::Library(LibraryId(id)),
            scope: Scope::Compile,
        }
    }

    fn names(db: &dyn Db) -> Vec<String> {
        boot_main_classes(db)
            .iter()
            .map(|c| c.binary_name.clone())
            .collect()
    }

    #[test]
    fn finds_spring_boot_application_main() {
        let fx = fixture_with_modules(
            "//- /boot/App.java\npackage boot;\n\n@org.springframework.boot.autoconfigure.SpringBootApplication\npublic class App {\n    public static void main(String[] args) {}\n}\n",
            &["/boot/App.java"],
            vec![compile_dep(0)],
            vec![boot_lib()],
        );
        let found = boot_main_classes(&fx.db);
        assert_eq!(names(&fx.db), vec!["boot.App"]);
        assert!(found[0].spring_boot_application);
        assert_eq!(found[0].module, "boot-app");
        assert_eq!(u32::from(found[0].range.len()), "App".len() as u32);
        assert_eq!(
            u32::from(found[0].main_method_range.len()),
            "main".len() as u32
        );
    }

    /// 依赖是 starter（spring-boot 在传递闭包里）也算 Boot 模块。
    #[test]
    fn starter_dependency_counts_as_boot() {
        let fx = fixture_with_modules(
            "//- /boot/App.java\npackage boot;\npublic class App {\n    public static void main(String[] args) {}\n}\n",
            &["/boot/App.java"],
            vec![compile_dep(0), compile_dep(1)],
            vec![
                LibraryData {
                    name: "org.springframework.boot:spring-boot-starter-web:3.4.5".to_owned(),
                    jar: "/m2/starter-web.jar".into(),
                    sources: None,
                },
                boot_lib(),
            ],
        );
        assert_eq!(names(&fx.db), vec!["boot.App"]);
    }

    /// test 作用域的 Boot 依赖不算：模块的主代码不能依赖它。
    #[test]
    fn test_scope_boot_dependency_does_not_count() {
        let fx = fixture_with_modules(
            "//- /boot/App.java\npackage boot;\npublic class App {\n    public static void main(String[] args) {}\n}\n",
            &["/boot/App.java"],
            vec![base_db::Dependency {
                target: DependencyTarget::Library(LibraryId(0)),
                scope: Scope::Test,
            }],
            vec![boot_lib()],
        );
        assert!(boot_main_classes(&fx.db).is_empty());
    }

    /// 各种写法的主方法和不该算的情况。
    #[test]
    fn main_method_shapes() {
        let fx = fixture_with_modules(
            r#"
//- /boot/Ok.java
package boot;
public class Ok {
    public static void main(String... args) {}
}
//- /boot/Qualified.java
package boot;
public class Qualified {
    public static final void main(java.lang.String[] args) {}
}
//- /boot/NotStatic.java
package boot;
public class NotStatic {
    public void main(String[] args) {}
}
//- /boot/NotPublic.java
package boot;
class NotPublic {
    static void main(String[] args) {}
}
//- /boot/WrongParams.java
package boot;
public class WrongParams {
    public static void main() {}
}
//- /boot/WrongType.java
package boot;
public class WrongType {
    public static void main(int[] args) {}
}
//- /boot/Generic.java
package boot;
public class Generic {
    public static <T> void main(String[] args) {}
}
//- /boot/Interface.java
package boot;
interface Interface {
    public static void main(String[] args) {}
}
//- /plain/PlainApp.java
package plain;
public class PlainApp {
    public static void main(String[] args) {}
}
"#,
            &[
                "/boot/Ok.java",
                "/boot/Qualified.java",
                "/boot/NotStatic.java",
                "/boot/NotPublic.java",
                "/boot/WrongParams.java",
                "/boot/WrongType.java",
                "/boot/Generic.java",
                "/boot/Interface.java",
            ],
            vec![compile_dep(0)],
            vec![boot_lib()],
        );
        // plain 模块没有 Boot 依赖；boot 模块里只有 Ok 和 Qualified 算
        assert_eq!(names(&fx.db), vec!["boot.Ok", "boot.Qualified"]);
        let found = boot_main_classes(&fx.db);
        assert!(!found.iter().any(|c| c.binary_name.contains("Plain")));
    }

    /// `@SpringBootApplication` 的排前面；继承来的 main 不算（声明类才算）。
    #[test]
    fn sorts_application_first_and_ignores_inherited_main() {
        let fx = fixture_with_modules(
            r#"
//- /boot/ZBase.java
package boot;
public class ZBase {
    public static void main(String[] args) {}
}
//- /boot/Child.java
package boot;
public class Child extends ZBase {}
//- /boot/App.java
package boot;
@interface SpringBootApplication {}
@SpringBootApplication
public class App {
    public static void main(String[] args) {}
}
"#,
            &["/boot/ZBase.java", "/boot/Child.java", "/boot/App.java"],
            vec![compile_dep(0)],
            vec![boot_lib()],
        );
        assert_eq!(names(&fx.db), vec!["boot.App", "boot.ZBase"]);
        let found = boot_main_classes(&fx.db);
        assert!(found[0].spring_boot_application);
        assert!(!found[1].spring_boot_application);
    }
}
