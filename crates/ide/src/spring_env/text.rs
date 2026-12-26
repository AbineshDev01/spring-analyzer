//! 配置值和 profile 表达式的文本处理。

use ide_db::spring::canonical;

/// 键或值看起来是密码之类的东西：不在悬停里显示启动配置里的原文。
pub fn is_secret(key: &str, value: &str) -> bool {
    let key = canonical(key);
    [
        "password",
        "passwd",
        "secret",
        "token",
        "credential",
        "apikey",
        "privatekey",
    ]
    .iter()
    .any(|word| key.contains(word))
        || value.split_once("://").is_some_and(|(_, rest)| {
            rest.split(['/', '?'])
                .next()
                .and_then(|authority| authority.rsplit_once('@'))
                .is_some_and(|(user, _)| user.contains(':'))
        })
}

/// 文档分隔行（YAML 的 `---`，properties 的 `#---` / `!---`）的位置。
pub(super) fn separators(name: &str, text: &str) -> Vec<usize> {
    let yaml = !name.ends_with(".properties");
    let mut offset = 0;
    let mut out = Vec::new();
    for line in text.split_inclusive('\n') {
        let content = line.trim_end();
        if (yaml && (content == "---" || content.starts_with("--- ")))
            || (!yaml && matches!(content, "#---" | "!---"))
        {
            out.push(offset);
        }
        offset += line.len();
    }
    out
}

/// 逗号分隔的值，以及 YAML 列表（`key[0]`、`key[1]`……）。
pub(super) fn list_values<'a>(
    properties: impl IntoIterator<Item = (&'a str, &'a str)>,
    key: &str,
) -> Vec<String> {
    properties
        .into_iter()
        .filter(|(k, _)| {
            let k = canonical(k);
            k == key
                || k.strip_prefix(key)
                    .is_some_and(|rest| rest.starts_with('['))
        })
        .flat_map(|(_, value)| value.split(','))
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .collect()
}

/// `@Profile` / `on-profile` 的表达式：`!`、`&`、`|`、括号。写错了（比如不带括号混用
/// `&` 和 `|`，Spring 会报错）返回 `None`。
pub(crate) fn profile_matches(expression: &str, active: &[String]) -> Option<bool> {
    fn skip(text: &mut &str) {
        *text = text.trim_start();
    }
    fn unary(text: &mut &str, active: &[String]) -> Option<bool> {
        skip(text);
        if let Some(rest) = text.strip_prefix('!') {
            *text = rest;
            return unary(text, active).map(|value| !value);
        }
        if let Some(rest) = text.strip_prefix('(') {
            *text = rest;
            let value = binary(text, active)?;
            skip(text);
            *text = text.strip_prefix(')')?;
            return Some(value);
        }
        let end = text.find(['!', '&', '|', '(', ')']).unwrap_or(text.len());
        let name = text[..end].trim();
        *text = &text[end..];
        (!name.is_empty()).then(|| active.iter().any(|profile| profile == name))
    }
    fn binary(text: &mut &str, active: &[String]) -> Option<bool> {
        let mut value = unary(text, active)?;
        let mut operator = None;
        loop {
            skip(text);
            let Some(next) = text.chars().next().filter(|c| matches!(c, '&' | '|')) else {
                return Some(value);
            };
            if operator.is_some_and(|op| op != next) {
                return None;
            }
            operator = Some(next);
            *text = &text[1..];
            let right = unary(text, active)?;
            value = if next == '&' {
                value && right
            } else {
                value || right
            };
        }
    }
    let mut text = expression;
    let value = binary(&mut text, active)?;
    text.trim().is_empty().then_some(value)
}

pub(super) fn any_profile_matches(expressions: &[String], active: &[String]) -> bool {
    expressions
        .iter()
        .any(|expression| profile_matches(expression, active) == Some(true))
}

pub(super) fn interpolate(
    text: &str,
    stack: &mut Vec<String>,
    lookup: &dyn Fn(&str) -> Option<String>,
) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find("${") {
        // `\${`：转义
        if rest[..at].ends_with('\\') {
            out.push_str(&rest[..at - 1]);
            out.push_str("${");
            rest = &rest[at + 2..];
            continue;
        }
        out.push_str(&rest[..at]);
        let body = &rest[at + 2..];
        // 默认值里可以再有 `${...}`
        let mut depth = 1;
        let mut end = None;
        for (i, c) in body.char_indices() {
            match c {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                end = Some(i);
                break;
            }
        }
        let Some(end) = end else {
            out.push_str(&rest[at..]);
            return out;
        };
        let content = interpolate(&body[..end], stack, lookup);
        let (key, default) = match content.split_once(':') {
            Some((key, default)) => (key, Some(default)),
            None => (content.as_str(), None),
        };
        let value = (!stack.iter().any(|k| k == key))
            .then(|| lookup(key))
            .flatten();
        match (value, default) {
            (Some(value), _) => {
                stack.push(key.to_owned());
                out.push_str(&interpolate(&value, stack, lookup));
                stack.pop();
            }
            (None, Some(default)) => out.push_str(default),
            (None, None) => out.push_str(&rest[at..at + 2 + end + 1]),
        }
        rest = &body[end + 1..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_expressions() {
        let active = ["dev".to_owned(), "eu west".to_owned()];
        for (expression, expected) in [
            ("dev", Some(true)),
            ("!dev", Some(false)),
            ("dev & !prod", Some(true)),
            ("prod | (dev & eu west)", Some(true)),
            ("!(dev | prod)", Some(false)),
            // Spring 报错的写法
            ("a & b | c", None),
            ("(dev", None),
            ("", None),
        ] {
            assert_eq!(
                profile_matches(expression, &active),
                expected,
                "{expression}"
            );
        }
    }

    #[test]
    fn placeholders() {
        let lookup = |key: &str| match key {
            "a" => Some("${b}".to_owned()),
            "b" => Some("1".to_owned()),
            "loop" => Some("x${loop}".to_owned()),
            _ => None,
        };
        let resolve = |text: &str| interpolate(text, &mut Vec::new(), &lookup);
        assert_eq!(resolve("${a}/${none:${b}2}/${none:}"), "1/12/");
        assert_eq!(resolve("${none} \\${a}"), "${none} ${a}");
        assert_eq!(resolve("${loop}"), "x${loop}");
        assert_eq!(resolve("${open"), "${open");
    }

    #[test]
    fn secrets() {
        assert!(is_secret("spring.datasource.password", "x"));
        assert!(is_secret("app.apiKey", "x"));
        assert!(is_secret(
            "spring.data.mongodb.uri",
            "mongodb://u:p@host/db"
        ));
        assert!(!is_secret(
            "spring.datasource.url",
            "jdbc:postgresql://h:5432/db"
        ));
    }
}
