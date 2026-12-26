//! Bean 只在满足条件时才注册：`@Profile` 和 `@ConditionalOnProperty`，写在类、`@Bean` 方法或
//! 外层配置类上都算。按应用实际得到的配置（[`crate::spring_env`]）判断。
//!
//! 别的 `@Conditional…` 和组合注解里的 `@Profile` 不判断，当作满足。

use syntax::{
    ast::{self, AstNode},
    SyntaxNode,
};

use crate::{
    endpoints::{annotations, attribute_strings},
    spring_env::{profile_matches, ProfilesFrom, SpringEnvironment},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum BeanCondition {
    /// `@Profile({"a", "!b"})`：满足一个就行
    Profile(Vec<String>),
    Property {
        /// 拼上 `prefix` 的完整键，都要满足
        keys: Vec<String>,
        having: String,
        match_if_missing: bool,
    },
}

fn property_condition(annotation: &ast::Annotation) -> Option<BeanCondition> {
    let names = attribute_strings(annotation, &["value", "name"]);
    let mut prefix = attribute_strings(annotation, &["prefix"])
        .concat()
        .trim()
        .to_owned();
    if !prefix.is_empty() && !prefix.ends_with('.') {
        prefix.push('.');
    }
    let match_if_missing = annotation
        .arg_list()?
        .args()
        .filter(|arg| {
            arg.name_ref()
                .is_some_and(|name| name.text() == "matchIfMissing")
        })
        .any(|arg| {
            arg.value_expr()
                .is_some_and(|e| e.syntax().text() == "true")
        });
    (!names.is_empty()).then(|| BeanCondition::Property {
        keys: names.iter().map(|name| format!("{prefix}{name}")).collect(),
        having: attribute_strings(annotation, &["havingValue"]).concat(),
        match_if_missing,
    })
}

/// 声明（类或方法）自己的，以及外层类的条件。
pub(crate) fn conditions_of(declaration: &SyntaxNode) -> Vec<BeanCondition> {
    declaration
        .ancestors()
        .flat_map(|node| annotations(&node))
        .filter_map(|(name, annotation)| match name.as_str() {
            "Profile" => {
                let profiles = attribute_strings(&annotation, &["value"]);
                (!profiles.is_empty()).then_some(BeanCondition::Profile(profiles))
            }
            "ConditionalOnProperty" => property_condition(&annotation),
            _ => None,
        })
        .collect()
}

/// 没注册的原因；注册了（或者判断不了）返回 `None`。
pub(crate) fn unmet(conditions: &[BeanCondition], env: &SpringEnvironment) -> Option<String> {
    conditions.iter().find_map(|condition| match condition {
        BeanCondition::Profile(expressions) => {
            let results: Vec<Option<bool>> = expressions
                .iter()
                .map(|expression| profile_matches(expression, &env.profiles))
                .collect();
            results
                .iter()
                .all(|result| *result == Some(false))
                .then(|| format!("@Profile(\"{}\")", expressions.join("\", \"")))
        }
        BeanCondition::Property {
            keys,
            having,
            match_if_missing,
        } => keys.iter().find_map(|key| {
            let value = env
                .property(key)
                .and_then(|property| property.value.as_deref());
            let met = match value {
                None => *match_if_missing,
                // 里面还有找不到的占位符：判断不了
                Some(value) if value.contains("${") => true,
                Some(value) if having.is_empty() => !value.eq_ignore_ascii_case("false"),
                Some(value) => value.eq_ignore_ascii_case(having),
            };
            (!met).then(|| match value {
                Some(value) => format!("{key} = {value}"),
                None => base_db::tr!("没有设置 {key}", "{key} is not set"),
            })
        }),
    })
}

/// 用户自己定过 profile。没定过时 `@Profile("dev")` 的 Bean 不算排除：可能只是在别处设置。
pub(crate) fn profiles_known(env: &SpringEnvironment) -> bool {
    env.profiles_from != ProfilesFrom::Default
}
