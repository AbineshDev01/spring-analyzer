//! 应用会读的配置文件，按文档拆开并排好优先级。

use base_db::{workspace, Db, DependencyTarget, ModuleId, ResourceFile};
use ide_db::spring::{self, ConfigProperty};
use rustc_hash::FxHashSet;

use super::text::{list_values, separators};

/// 配置文件里的一个文档。
pub(super) struct Document {
    /// 越大越优先，见 [`rank`]
    pub(super) rank: (bool, usize, bool, u8, usize),
    /// 文件专属的 profile（`application-dev.yml`）
    pub(super) profile: Option<String>,
    /// `on-profile` 的表达式，满足一个就行
    pub(super) conditions: Vec<String>,
    pub(super) shadowed: bool,
    pub(super) file: String,
    pub(super) properties: Vec<ConfigProperty>,
}

/// 配置文件在哪里：模块外的 `config/`（或根目录），还是类路径上；是否在 `config/` 子目录里。
/// Boot 不读的位置返回 `None`。
fn place(resource: &ResourceFile, test: bool) -> Option<(bool, bool, bool)> {
    let dir = format!("{}/", resource.dir);
    for (marker, in_tests) in [
        ("/src/main/resources/", false),
        ("/src/test/resources/", true),
    ] {
        if let Some(at) = dir.rfind(marker) {
            if in_tests && !test {
                return None;
            }
            return match &dir[at + marker.len()..] {
                "" => Some((false, false, in_tests)),
                "config/" => Some((false, true, in_tests)),
                _ => None,
            };
        }
    }
    Some((dir.ends_with("/config/"), dir.ends_with("/config/"), false))
}

/// `bootstrap.yml` 只有 Spring Cloud 才读。
fn uses_spring_cloud(db: &dyn Db, module: Option<ModuleId>) -> bool {
    let project = workspace(db).project(db);
    module
        .and_then(|module| project.modules.get(module.0 as usize))
        .is_some_and(|data| {
            data.dependencies.iter().any(|dependency| {
                matches!(dependency.target, DependencyTarget::Library(id)
                    if project.library(id).name.starts_with("org.springframework.cloud:spring-cloud-starter-bootstrap:"))
            })
        })
}

pub(super) fn documents(db: &dyn Db, module: Option<ModuleId>, test: bool) -> Vec<Document> {
    let visibility = crate::beans::module_visibility(db);
    let modules = module.and_then(|module| visibility.get(module.0 as usize));
    let cloud = uses_spring_cloud(db, module);
    let mut files: Vec<(usize, &ResourceFile, (bool, bool, bool))> = workspace(db)
        .resources(db)
        .iter()
        .filter(|resource| {
            spring::is_spring_config_name(&resource.name)
                && (cloud || !resource.name.starts_with("bootstrap"))
        })
        .filter_map(|resource| {
            // 类路径上的先后：自己在前
            let order = match (modules, resource.module) {
                (Some(seen), Some(owner)) => seen.iter().position(|m| *m == owner)?,
                _ => 0,
            };
            let place = place(resource, test)?;
            // 工作目录里的 `config/` 只有应用自己的
            (!place.0 || order == 0).then_some((order, resource, place))
        })
        .collect();
    // 测试资源在类路径最前面
    files.sort_by_key(|(order, resource, (_, _, in_tests))| {
        (
            !in_tests,
            *order,
            resource.dir.clone(),
            resource.name.clone(),
        )
    });
    let mut loaded = FxHashSet::default();
    let mut out = Vec::new();
    for (_, resource, (outside, config_dir, _)) in files {
        let Some((stem, extension)) = resource.name.rsplit_once('.') else {
            continue;
        };
        let base = if stem.starts_with("bootstrap") {
            "bootstrap"
        } else {
            "application"
        };
        let profile = match stem[base.len()..].strip_prefix('-') {
            Some(profile) if !profile.is_empty() => Some(profile.to_owned()),
            None if stem.len() == base.len() => None,
            // `applicationContext.yml`：不是配置文件
            _ => continue,
        };
        let shadowed = !loaded.insert((outside, config_dir, resource.name.clone()));
        let format = match extension {
            "properties" => 2,
            "yml" => 1,
            _ => 0,
        };
        let mut properties = Vec::new();
        spring::parse_resource(resource, &mut properties);
        let separators = separators(&resource.name, &resource.text);
        let mut parts: Vec<Vec<ConfigProperty>> = vec![Vec::new(); separators.len() + 1];
        for property in properties {
            let start = usize::from(property.key_range.start());
            parts[separators.partition_point(|at| *at < start)].push(property);
        }
        for (index, properties) in parts.into_iter().enumerate() {
            let pairs = || {
                properties
                    .iter()
                    .map(|p| (p.key.as_str(), p.value.as_str()))
            };
            let mut conditions = list_values(pairs(), "spring.config.activate.onprofile");
            if profile.is_none() {
                // Spring Boot 2.3 以前的写法
                conditions.extend(list_values(pairs(), "spring.profiles"));
            }
            // `bootstrap` 属于父上下文，最低
            let rank = if base == "bootstrap" {
                (false, 0, false, 0, 0)
            } else {
                (outside, 1, config_dir, format, index)
            };
            out.push(Document {
                rank,
                profile: profile.clone(),
                conditions,
                shadowed,
                file: if config_dir {
                    format!("config/{}", resource.name)
                } else {
                    resource.name.to_string()
                },
                properties,
            });
        }
    }
    out
}
