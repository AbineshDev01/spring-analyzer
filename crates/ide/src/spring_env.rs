//! 应用启动后实际得到的配置：同一个键在几处都有值时哪个赢。
//!
//! 按 Spring Boot 的规则排（高的在前）：启动时给的参数 / 环境变量；模块外 `config/` 目录里的
//! 文件；类路径上的文件。每一组里 profile 专属文件盖过普通文件，后激活的 profile 盖过先激活的，
//! `config/` 子目录盖过根目录，`.properties` 盖过 `.yml` 盖过 `.yaml`；同一个文件里后面的文档
//! 盖过前面的，`spring.config.activate.on-profile` 不满足的文档不算。
//!
//! 看不到的来源：操作系统的环境变量、`spring.config.import` 的文件（列在 `imports` 里）、
//! 配置中心、`@PropertySource`。

mod documents;
mod text;

use std::sync::Arc;

use base_db::{workspace, Db, FileId, ModuleId, SpringOverride};
use ide_db::{spring::canonical, spring_metadata::MetadataSet};
use rustc_hash::{FxHashMap, FxHashSet};
use syntax::TextRange;

use documents::{documents, Document};
pub use text::is_secret;
pub(crate) use text::profile_matches;
use text::{any_profile_matches, interpolate, list_values};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpringEnvironment {
    /// 从哪个模块的角度看（它的类路径决定读哪些文件）
    pub module: Option<ModuleId>,
    /// 激活的 profile，后面的优先
    pub profiles: Vec<String>,
    pub profiles_from: ProfilesFrom,
    pub properties: Vec<EnvironmentProperty>,
    /// `spring.config.import` 的目标：没有读，里面的值可能盖过这里的
    pub imports: Vec<String>,
    index: FxHashMap<String, usize>,
    /// 环境变量名（[`env_form`]）→ 下标：哪个文件里都没写过的键只能这样找到
    env_index: FxHashMap<String, usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfilesFrom {
    /// 哪里都没设置：Spring 用名为 `default` 的 profile
    Default,
    /// 设置它的配置文件
    File(String),
    /// 启动时给的（[`SpringOverride::source`]）
    Launch(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvironmentProperty {
    pub key: String,
    /// 赢的那个值，`${...}` 已经代入；全部候选都没激活时为 `None`
    pub value: Option<String>,
    /// 优先级高的在前；有 `value` 时第一个就是赢的
    pub candidates: Vec<PropertyCandidate>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyCandidate {
    /// 原样的值
    pub value: String,
    /// 文件名（`config/` 目录里的带上它），或启动配置的名字
    pub source: String,
    /// 配置文件里键的位置
    pub location: Option<(FileId, TextRange)>,
    pub status: CandidateStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CandidateStatus {
    Active,
    /// 需要的 profile 没有激活
    Inactive(String),
    /// 类路径上靠前的模块有同名文件，这个文件不会被读
    Shadowed,
}

impl SpringEnvironment {
    pub fn property(&self, key: &str) -> Option<&EnvironmentProperty> {
        self.position(key).map(|i| &self.properties[i])
    }

    fn position(&self, key: &str) -> Option<usize> {
        let exact = self.index.get(&canonical(key));
        exact
            .or_else(|| self.env_index.get(&env_form(key)))
            .copied()
    }

    /// 代入 `${...}`。没有默认值又找不到的原样留下。
    pub fn interpolate(&self, text: &str) -> String {
        interpolate(text, &mut Vec::new(), &|key| {
            let found = &self.properties[self.position(key)?];
            (found.candidates[0].status == CandidateStatus::Active)
                .then(|| found.candidates[0].value.clone())
        })
    }
}

/// 环境变量名和键比较用的形式：Spring 把 `.` 换成 `_`、去掉 `-`。
fn env_form(key: &str) -> String {
    canonical(key)
        .chars()
        .filter(|c| !matches!(c, '.' | '[' | ']'))
        .collect()
}

/// 从哪个应用的角度看模块里的文件：模块自己有启动类就是它自己；库模块只被一个应用用到时是
/// 那个应用，否则还是它自己。
pub(crate) fn application_module(db: &dyn Db, module: ModuleId) -> ModuleId {
    let mains = crate::boot_mains::boot_main_classes(db);
    if mains.iter().any(|main| main.module_id == module) {
        return module;
    }
    let visibility = crate::beans::module_visibility(db);
    let mut users: Vec<ModuleId> = mains
        .iter()
        .map(|main| main.module_id)
        .filter(|user| {
            visibility
                .get(user.0 as usize)
                .is_some_and(|seen| seen.contains(&module))
        })
        .collect();
    users.dedup();
    match users[..] {
        [user] => user,
        _ => module,
    }
}

pub(crate) fn environment_of_file(db: &dyn Db, file_id: FileId) -> Arc<SpringEnvironment> {
    if let Some(resource) = base_db::resource_file(db, file_id) {
        let test = format!("{}/", resource.dir).contains("/src/test/resources/");
        return environment_for(db, resource.module, test);
    }
    let (module, test) = crate::beans::location(db, file_id);
    environment_for(db, module, test)
}

pub(crate) fn environment_at(
    db: &dyn Db,
    path: &std::path::Path,
    profiles: Option<&[String]>,
) -> Arc<SpringEnvironment> {
    let (module, test) = match workspace(db).project(db).module_at(path) {
        Some((module, test)) => (Some(module), test),
        None => (None, false),
    };
    let test = test
        || path
            .components()
            .collect::<Vec<_>>()
            .windows(2)
            .any(|pair| pair[0].as_os_str() == "src" && pair[1].as_os_str() == "test");
    let Some(profiles) = profiles else {
        return environment_for(db, module, test);
    };
    let mut overrides = vec![SpringOverride {
        source: "requested".to_owned(),
        key: "spring.profiles.active".to_owned(),
        value: profiles.join(","),
        env: false,
    }];
    overrides.extend(workspace(db).spring_overrides(db).iter().cloned());
    let module = module.map(|module| application_module(db, module));
    let mut environment = resolve(db, module, test, &overrides);
    environment.profiles_from = ProfilesFrom::Launch("requested".to_owned());
    Arc::new(environment)
}

pub(crate) fn environment_for(
    db: &dyn Db,
    module: Option<ModuleId>,
    test: bool,
) -> Arc<SpringEnvironment> {
    environment(
        db,
        module.map(|module| application_module(db, module)),
        test,
    )
}

/// 激活的 profile，按 Spring Boot 的顺序：`include` 的在前，再是 `active` 的，组
/// （`spring.profiles.group.x`）紧跟在组名后面。
fn active_profiles(
    documents: &[Document],
    overrides: &[SpringOverride],
) -> (Vec<String>, ProfilesFrom) {
    let mut base: Vec<&Document> = documents
        .iter()
        .filter(|doc| doc.profile.is_none() && doc.conditions.is_empty() && !doc.shadowed)
        .collect();
    base.sort_by_key(|doc| std::cmp::Reverse(doc.rank));
    let lookup = |key: &str| {
        let wanted = env_form(key);
        overrides
            .iter()
            .find(|o| {
                if o.env {
                    env_form(&o.key) == wanted
                } else {
                    canonical(&o.key) == canonical(key)
                }
            })
            .map(|o| o.value.clone())
            .or_else(|| {
                base.iter()
                    .flat_map(|doc| doc.properties.iter().rev())
                    .find(|p| canonical(&p.key) == canonical(key))
                    .map(|p| p.value.clone())
            })
    };
    // 设置了 `key` 的来源，优先级高的在前
    let read = |key: &str| -> Vec<(Vec<String>, ProfilesFrom)> {
        let names = |pairs: &mut dyn Iterator<Item = (&str, &str)>| -> Vec<String> {
            // 先代入再按逗号分：`${ACTIVE:dev,eu}`
            let pairs: Vec<(String, String)> = pairs
                .map(|(k, v)| (k.to_owned(), interpolate(v, &mut Vec::new(), &lookup)))
                .collect();
            let pairs = pairs.iter().map(|(k, v)| (k.as_str(), v.as_str()));
            list_values(pairs, &canonical(key))
        };
        let wanted = env_form(key);
        let launch = overrides
            .iter()
            .filter(|o| env_form(&o.key) == wanted)
            .map(|o| {
                let values = names(&mut std::iter::once((key, o.value.as_str())));
                (values, ProfilesFrom::Launch(o.source.clone()))
            });
        let files = base.iter().filter_map(|doc| {
            let pairs = &mut doc
                .properties
                .iter()
                .map(|p| (p.key.as_str(), p.value.as_str()));
            let values = names(pairs);
            (!values.is_empty()).then(|| (values, ProfilesFrom::File(doc.file.clone())))
        });
        launch.chain(files).collect()
    };
    let first = |key: &str| read(key).into_iter().next();
    let (active, mut from) = first("spring.profiles.active")
        .filter(|(names, _)| !names.is_empty())
        .unwrap_or((Vec::new(), ProfilesFrom::Default));
    // `include` 每个来源的都算，不是只取优先级最高的
    let mut names = Vec::new();
    for (included, source) in read("spring.profiles.include") {
        if from == ProfilesFrom::Default && !included.is_empty() {
            from = source;
        }
        names.extend(included);
    }
    names.extend(active);
    if names.is_empty() {
        (names, from) = first("spring.profiles.default")
            .unwrap_or((vec!["default".to_owned()], ProfilesFrom::Default));
    }
    let mut stack: Vec<String> = names.into_iter().rev().collect();
    let mut expanded: Vec<String> = Vec::new();
    while let Some(name) = stack.pop() {
        if expanded.contains(&name) {
            continue;
        }
        let members = first(&format!("spring.profiles.group.{name}"));
        expanded.push(name);
        stack.extend(
            members
                .into_iter()
                .flat_map(|(names, _)| names.into_iter().rev()),
        );
    }
    (expanded, from)
}

/// `a.b[0].c` 属于列表 `a.b`；不在列表里的键返回它自己（`a.b=x,y` 也是整个列表）。
fn list_name(key: &str) -> &str {
    key.match_indices('[')
        .find(|(at, _)| key[at + 1..].starts_with(|c: char| c.is_ascii_digit()))
        .map_or(key, |(at, _)| &key[..at])
}

#[salsa::tracked]
fn environment(db: &dyn Db, module: Option<ModuleId>, test: bool) -> Arc<SpringEnvironment> {
    let overrides = workspace(db).spring_overrides(db);
    Arc::new(resolve(db, module, test, overrides))
}

fn resolve(
    db: &dyn Db,
    module: Option<ModuleId>,
    test: bool,
    overrides: &[SpringOverride],
) -> SpringEnvironment {
    let mut documents = documents(db, module, test);
    let (profiles, profiles_from) = active_profiles(&documents, overrides);

    for doc in &mut documents {
        if let Some(profile) = &doc.profile {
            // 没激活的排在激活的后面，见下面的排序
            doc.rank.1 = profiles
                .iter()
                .position(|p| p == profile)
                .map_or(0, |i| i + 2);
        }
    }
    let status = |doc: &Document| {
        if doc.shadowed {
            return CandidateStatus::Shadowed;
        }
        match &doc.profile {
            Some(profile) if !profiles.contains(profile) => {
                CandidateStatus::Inactive(profile.clone())
            }
            _ if !doc.conditions.is_empty() && !any_profile_matches(&doc.conditions, &profiles) => {
                CandidateStatus::Inactive(doc.conditions.join(", "))
            }
            _ => CandidateStatus::Active,
        }
    };
    documents
        .sort_by_key(|doc| std::cmp::Reverse((status(doc) == CandidateStatus::Active, doc.rank)));

    let mut properties: Vec<EnvironmentProperty> = Vec::new();
    let mut index: FxHashMap<String, usize> = FxHashMap::default();
    let mut imports = Vec::new();
    let mut add = |properties: &mut Vec<EnvironmentProperty>, key: &str, candidate| {
        let at = *index.entry(canonical(key)).or_insert_with(|| {
            properties.push(EnvironmentProperty {
                key: key.to_owned(),
                value: None,
                candidates: Vec::new(),
            });
            properties.len() - 1
        });
        properties[at].candidates.push(candidate);
    };
    // 列表整个替换，不按下标合并：键的 `[` 之前 → 提供它的文档（或启动配置）
    let mut list_owner: FxHashMap<String, usize> = FxHashMap::default();
    if !overrides.is_empty() {
        let mut names: FxHashMap<String, String> = FxHashMap::default();
        for doc in &documents {
            for property in &doc.properties {
                names
                    .entry(env_form(&property.key))
                    .or_insert_with(|| property.key.clone());
            }
        }
        let set = MetadataSet::load(db);
        for property in set.properties() {
            names
                .entry(env_form(&property.name))
                .or_insert_with(|| property.name.clone());
        }
        for found in overrides.iter() {
            let key = found
                .env
                .then(|| names.get(&env_form(&found.key)))
                .flatten();
            let candidate = PropertyCandidate {
                value: found.value.clone(),
                source: found.source.clone(),
                location: None,
                status: CandidateStatus::Active,
            };
            // 占位符可以直接用环境变量名
            if key.is_some_and(|key| canonical(key) != canonical(&found.key)) {
                add(&mut properties, &found.key, candidate.clone());
            }
            let key = key.unwrap_or(&found.key);
            let owner = overrides.iter().position(|o| o.source == found.source);
            list_owner
                .entry(list_name(&canonical(key)).to_owned())
                .or_insert(documents.len() + owner.unwrap_or(0));
            add(&mut properties, key, candidate);
        }
    }
    let mut later = Vec::new();
    for (number, doc) in documents.iter().enumerate() {
        let status = status(doc);
        // 同一个文档里重复的键，后面的赢
        for property in doc.properties.iter().rev() {
            let key = canonical(&property.key);
            if status == CandidateStatus::Active
                && (key == "spring.config.import" || key.starts_with("spring.config.import["))
            {
                imports.push(property.value.clone());
            }
            let candidate = PropertyCandidate {
                value: property.value.clone(),
                source: doc.file.clone(),
                location: Some((property.file_id, property.key_range)),
                status: status.clone(),
            };
            if status == CandidateStatus::Active {
                let list = list_name(&key);
                let owner = *list_owner.entry(list.to_owned()).or_insert(number);
                if list != key && owner != number {
                    later.push((property.key.clone(), candidate));
                    continue;
                }
            }
            add(&mut properties, &property.key, candidate);
        }
    }
    let mut result = SpringEnvironment {
        module,
        profiles,
        profiles_from,
        properties: Vec::new(),
        imports,
        index: FxHashMap::default(),
        env_index: FxHashMap::default(),
    };
    // 被更高的列表整个盖住、那个列表又没有这个下标的项：没有值
    let mut dropped = FxHashSet::default();
    for (key, candidate) in later {
        let canonical = canonical(&key);
        if !index.contains_key(&canonical) {
            dropped.insert(canonical.clone());
        }
        let at = *index.entry(canonical).or_insert_with(|| {
            properties.push(EnvironmentProperty {
                key,
                value: None,
                candidates: Vec::new(),
            });
            properties.len() - 1
        });
        properties[at].candidates.push(candidate);
    }
    for property in &mut properties {
        // 盖住的列表项排在没激活的前面
        property
            .candidates
            .sort_by_key(|c| c.status != CandidateStatus::Active);
    }
    let env_index = |index: &FxHashMap<String, usize>| {
        let variables = overrides.iter().filter(|o| o.env);
        variables
            .filter_map(|o| Some((env_form(&o.key), *index.get(&canonical(&o.key))?)))
            .collect()
    };
    result.properties = properties;
    result.env_index = env_index(&index);
    result.index = index;
    let values: Vec<Option<String>> = result
        .properties
        .iter()
        .map(|property| {
            let first = &property.candidates[0];
            (first.status == CandidateStatus::Active
                && !dropped.contains(&canonical(&property.key)))
            .then(|| result.interpolate(&first.value))
        })
        .collect();
    for (property, value) in result.properties.iter_mut().zip(values) {
        property.value = value;
    }
    result.properties.sort_by(|a, b| a.key.cmp(&b.key));
    result.index = result
        .properties
        .iter()
        .enumerate()
        .map(|(i, property)| (canonical(&property.key), i))
        .collect();
    result.env_index = env_index(&result.index);
    result
}
