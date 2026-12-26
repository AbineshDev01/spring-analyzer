//! 悬停里的“实际的值”：哪个来源赢了，盖住了哪些，哪些没激活。

use base_db::{Db, SourceFile};
use hir::Definition;
use ide_db::spring_metadata::{self, PropertyDecl};

use crate::spring_env::{
    environment_for, is_secret, CandidateStatus, ProfilesFrom, PropertyCandidate, SpringEnvironment,
};

/// 列出的候选数上限。
const LIMIT: usize = 12;

fn shown(key: &str, candidate: &PropertyCandidate) -> String {
    // 启动配置里的密码不在编辑器里露出来；配置文件里的本来就看得见
    if candidate.location.is_none() && is_secret(key, &candidate.value) {
        return "••••••".to_owned();
    }
    let value: String = candidate.value.chars().take(120).collect();
    value.replace(['`', '\n'], " ")
}

/// 键在 `env` 里的值和来源。哪里都没有时返回 `None`。
pub(crate) fn value_lines(env: &SpringEnvironment, key: &str) -> Option<String> {
    let property = env.property(key)?;
    let profiles = env.profiles.join("`, `");
    let from = match &env.profiles_from {
        ProfilesFrom::Default => String::new(),
        ProfilesFrom::File(source) | ProfilesFrom::Launch(source) => format!(" ({source})"),
    };
    let first = &property.candidates[0];
    let mut lines = vec![match &property.value {
        Some(value) => {
            let hidden = first.location.is_none() || value != &first.value;
            let text = if hidden && is_secret(key, value) {
                "••••••".to_owned()
            } else {
                value.replace(['`', '\n'], " ")
            };
            base_db::tr!(
                "**实际的值：** `{text}`，profile `{profiles}`{from}",
                "**Resolved:** `{text}` with profile `{profiles}`{from}"
            )
        }
        None => base_db::tr!(
            "**没有值**，profile `{profiles}`{from}",
            "**Not set** with profile `{profiles}`{from}"
        ),
    }];
    for (i, candidate) in property.candidates.iter().take(LIMIT).enumerate() {
        let value = shown(key, candidate);
        let source = &candidate.source;
        lines.push(match &candidate.status {
            CandidateStatus::Active if i == 0 && property.value.is_some() => {
                format!("- **✓ `{source}`**: `{value}`")
            }
            CandidateStatus::Active => {
                let note = base_db::trs!("被盖住", "overridden");
                format!("- ~~`{source}`~~: `{value}` — {note}")
            }
            CandidateStatus::Inactive(profile) => {
                let note = base_db::tr!("需要 profile `{profile}`", "needs profile `{profile}`");
                format!("- `{source}`: `{value}` — {note}")
            }
            CandidateStatus::Shadowed => {
                let note = base_db::trs!(
                    "没有读：类路径前面有同名文件",
                    "not read: another module has this file earlier on the class path"
                );
                format!("- `{source}`: `{value}` — {note}")
            }
        });
    }
    if !env.imports.is_empty() {
        let imports = env.imports.join("`, `");
        lines.push(String::new());
        lines.push(base_db::tr!(
            "没有读 `spring.config.import` 的 `{imports}`，里面的值可能不同",
            "`spring.config.import` of `{imports}` is not read and may change this"
        ));
    }
    Some(lines.join("\n"))
}

/// `@ConfigurationProperties` 成员：绑定到它的键现在的值。
pub(crate) fn member_lines(db: &dyn Db, file: SourceFile, def: &Definition) -> Option<String> {
    let wanted = match def {
        Definition::Field(field) => PropertyDecl::Field(*field),
        Definition::Method(method) => PropertyDecl::Setter(*method),
        _ => return None,
    };
    let metadata = spring_metadata::source_metadata(db);
    let property = metadata
        .properties
        .iter()
        .find(|p| p.decl == Some(wanted))?;
    let (module, test) = crate::beans::location(db, file.file_id(db));
    let lines = value_lines(&environment_for(db, module, test), &property.name);
    let key = &property.name;
    Some(match lines {
        Some(lines) => format!("`{key}`\n\n{lines}"),
        None => base_db::tr!(
            "`{key}`：配置里没有",
            "`{key}`: not set in the configuration"
        ),
    })
}
