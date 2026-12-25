//! `@Scheduled` 注解值的静态校验（错误在启动期就炸，能离线证明）。
//!
//! 依据 spring-context 7.1.0 源码：
//! - `ScheduledAnnotationBeanPostProcessor.processScheduled`：
//!   - 六个触发属性（`cron` / `fixedDelay` / `fixedRate` / 三个 `*String`）
//!     一个都没给 → `IllegalStateException`（"Exactly one of the 'cron',
//!     'fixedDelay' or 'fixedRate' attributes is required"）；
//!   - `cron` 加 `initialDelay` / `initialDelayString` → `Assert` 失败
//!     （"'initialDelay' not supported for cron triggers"，在 CRON_DISABLED
//!     判断之前，`cron = "-"` 也触发）；
//!   - `initialDelay` 与 `initialDelayString` 同时给 → `Assert` 失败。
//! - `CronExpression.parse` / `CronField` / `BitsCronField` /
//!   `QuartzCronField`：六个字段（秒 分 时 日 月 周），值语法为 `*`、`?`
//!   （日/周）、区间 `a-b`、步进 `a/b` `a-b/c` `*/c`、逗号列表、月份/星期名
//!   （`JAN`…`DEC` / `MON`…`SUN`，大小写不敏感、子串替换）、Quartz 的 `L`
//!   `LW` `L-3` `nW`（日）和 `nL` `n#ord`（周）、宏 `@daily` 等。非法表达式
//!   解析即抛 `IllegalArgumentException`，调度注册失败。
//!
//! 只查字面量：`cron = "${…}"`（嵌入式值解析后才见真身）或常量引用解不出
//! 原文，跳过；`cron = "-"`（`CRON_DISABLED`）跳过校验。`fixedDelayString`
//! 等的时长格式（`DurationFormatterUtils.detectAndParse`）与 `zone`
//! （`ZoneId`，区域名要 tzdb）不查。`@Schedules` 容器和元注解上的
//! `@Scheduled` 不展开（漏报不误报）。

use base_db::{Db, SourceFile};
use hir::Semantics;
use syntax::{
    ast::{self, AstNode},
    SyntaxKind, TextRange,
};

use crate::aop_markers::resolved_annotations;
use crate::{Diagnostic, DiagnosticCode, Severity};

const SCHEDULED: &str = "org/springframework/scheduling/annotation/Scheduled";
const CRON_DISABLED: &str = "-";
const TRIGGERS: &[&str] = &[
    "cron",
    "fixedDelay",
    "fixedRate",
    "fixedDelayString",
    "fixedRateString",
];
const MONTHS: [&str; 12] = [
    "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
];
const DAYS: [&str; 7] = ["MON", "TUE", "WED", "THU", "FRI", "SAT", "SUN"];

pub(crate) fn diagnostics(db: &dyn Db, file: SourceFile) -> Vec<Diagnostic> {
    let root = base_db::parse(db, file).syntax_node();
    let sema = Semantics::new(db);
    let mut diagnostics = Vec::new();
    for method in root.descendants().filter_map(ast::MethodDecl::cast) {
        db.unwind_if_revision_cancelled();
        let annotations = resolved_annotations(db, &sema, file, method.syntax());
        let Some((_, annotation)) = annotations
            .iter()
            .find(|(class, _)| class.binary_name(db) == SCHEDULED)
        else {
            continue;
        };
        check(annotation, &mut diagnostics);
    }
    diagnostics
}

fn check(annotation: &ast::Annotation, out: &mut Vec<Diagnostic>) {
    let range = annotation.syntax().text_range();
    // cron 语法 + initialDelay 冲突
    if let Some((cron, cron_range)) = literal_arg(annotation, "cron") {
        if !cron.is_empty() {
            if initial_delay_set(annotation) == Some(true) {
                out.push(Diagnostic {
                    range,
                    message: "Spring: 'initialDelay' is not supported for cron triggers; \
                              scheduling this method fails at startup"
                        .to_string(),
                    severity: Severity::Warning,
                    code: DiagnosticCode::ScheduledMisconfiguration,
                    unused: false,
                });
            }
            if cron != CRON_DISABLED {
                if let Err(problem) = validate_cron(&cron) {
                    out.push(Diagnostic {
                        range: cron_range,
                        message: format!(
                            "Spring: invalid cron expression \"{cron}\": {problem}; \
                             scheduling this method fails at startup"
                        ),
                        severity: Severity::Warning,
                        code: DiagnosticCode::ScheduledMisconfiguration,
                        unused: false,
                    });
                }
            }
        }
    }
    // initialDelay 和 initialDelayString 同时给
    if let LongAttr::Value(value) = long_attr(annotation, "initialDelay") {
        if value >= 0 {
            if let Some((text, _)) = literal_arg(annotation, "initialDelayString") {
                if !text.is_empty() && !text.starts_with('-') {
                    out.push(Diagnostic {
                        range,
                        message: "Spring: specify 'initialDelay' or 'initialDelayString', \
                                  not both; scheduling this method fails at startup"
                            .to_string(),
                        severity: Severity::Warning,
                        code: DiagnosticCode::ScheduledMisconfiguration,
                        unused: false,
                    });
                }
            }
        }
    }
    // 触发属性缺失
    let mut opaque = false;
    let mut set = false;
    for key in TRIGGERS {
        if !has_arg_named(annotation, key) {
            continue;
        }
        match literal_arg(annotation, key) {
            Some((text, _)) => set |= !text.is_empty(),
            None => opaque = true,
        }
    }
    if !set && !opaque {
        out.push(Diagnostic {
            range,
            message: "Spring: exactly one of the 'cron', 'fixedDelay' or 'fixedRate' \
                      attributes is required; scheduling this method fails at startup"
                .to_string(),
            severity: Severity::Warning,
            code: DiagnosticCode::ScheduledMisconfiguration,
            unused: false,
        });
    }
}

/// effective 的 initialDelay 是否非负：`None` 是证明不了。
fn initial_delay_set(annotation: &ast::Annotation) -> Option<bool> {
    let string_set = literal_arg(annotation, "initialDelayString")
        .is_some_and(|(text, _)| !text.is_empty() && !text.starts_with('-'));
    match long_attr(annotation, "initialDelay") {
        LongAttr::Value(value) => Some(value >= 0 || string_set),
        LongAttr::Unset => Some(string_set),
        LongAttr::Opaque if string_set => Some(true),
        LongAttr::Opaque => None,
    }
}

enum LongAttr {
    Unset,
    Value(i64),
    Opaque,
}

/// `long` 属性：`initialDelay = 5` / `5L`。常量引用解不出。
fn long_attr(annotation: &ast::Annotation, key: &str) -> LongAttr {
    let Some(arg) = arg_named(annotation, key) else {
        return LongAttr::Unset;
    };
    let Some(expr) = arg.value_expr() else {
        return LongAttr::Opaque;
    };
    let text = expr.syntax().text().to_string();
    let text = text.trim().trim_end_matches(['L', 'l']);
    match parse_int(text) {
        Some(value) => LongAttr::Value(value),
        None => LongAttr::Opaque,
    }
}

/// 名为 `key` 的字符串属性：字面量内容 + 字面量范围。常量、占位符、拼接、
/// 转义、文本块返回 `None`（解不出原文）。
fn literal_arg(annotation: &ast::Annotation, key: &str) -> Option<(String, TextRange)> {
    let arg = arg_named(annotation, key)?;
    let expr = arg.value_expr()?;
    let token = expr.syntax().first_token()?;
    // 整个表达式必须是这一个字符串字面量（拼接里有常量就解不出）
    if token.kind() != SyntaxKind::STRING_LITERAL || expr.syntax().last_token()? != token {
        return None;
    }
    if token.text().starts_with("\"\"\"") {
        return None;
    }
    let inner = token.text().strip_prefix('"')?.strip_suffix('"')?;
    if inner.contains('\\') || inner.contains("${") {
        return None;
    }
    Some((inner.to_string(), token.text_range()))
}

fn arg_named(annotation: &ast::Annotation, key: &str) -> Option<ast::AnnotationArg> {
    let args = annotation.arg_list()?;
    args.args()
        .into_iter()
        .find(|arg| arg.name_ref().is_some_and(|name| name.text() == key))
}

fn has_arg_named(annotation: &ast::Annotation, key: &str) -> bool {
    arg_named(annotation, key).is_some()
}

/// `CronExpression.parse` 的移植：`Err` 带人能读的原因。
fn validate_cron(expression: &str) -> Result<(), String> {
    let expression = expression.trim();
    if expression.is_empty() {
        return Err("expression must not be empty".into());
    }
    let expression = resolve_macro(expression);
    // `tokenizeToStringArray(expression, " ")`：只按空格切，连续空格不算
    // 空字段，制表符等其它空白不是分隔符
    let fields: Vec<&str> = expression
        .split(' ')
        .filter(|field| !field.is_empty())
        .collect();
    if fields.len() != 6 {
        return Err(format!(
            "cron expression must consist of 6 fields (found {} in \"{expression}\")",
            fields.len()
        ));
    }
    bits_field(fields[0], 0, 59, "seconds")?;
    bits_field(fields[1], 0, 59, "minutes")?;
    bits_field(fields[2], 0, 23, "hours")?;
    days_of_month(fields[3])?;
    month(fields[4])?;
    days_of_week(fields[5])?;
    Ok(())
}

fn resolve_macro(expression: &str) -> &str {
    match expression.to_ascii_lowercase().as_str() {
        "@yearly" | "@annually" => "0 0 0 1 1 *",
        "@monthly" => "0 0 0 1 * *",
        "@weekly" => "0 0 0 * * 0",
        "@daily" | "@midnight" => "0 0 0 * * *",
        "@hourly" => "0 0 * * * *",
        _ => expression,
    }
}

/// 名字替换成序号（`replaceOrdinals`：先大写，再子串替换）。
fn replace_ordinals(value: &str, names: &[&str]) -> String {
    let mut value = value.to_uppercase();
    for (index, name) in names.iter().enumerate() {
        value = value.replace(name, &(index + 1).to_string());
    }
    value
}

/// 逗号列表里每个元素都是纯位域形式（`CronField.parseField`）。
fn bits_field(field: &str, min: i64, max: i64, label: &str) -> Result<(), String> {
    for element in field.split(',') {
        bits_element(element, min, max, label)?;
    }
    Ok(())
}

fn bits_element(element: &str, min: i64, max: i64, label: &str) -> Result<(), String> {
    if let Some((range_part, delta_part)) = element.split_once('/') {
        parse_range(range_part, min, max, label)?;
        let delta = parse_int(delta_part)
            .ok_or_else(|| format!("invalid incrementer '{delta_part}' in {label}"))?;
        if delta <= 0 {
            return Err(format!(
                "incrementer delta must be 1 or higher (found {delta})"
            ));
        }
        Ok(())
    } else {
        parse_range(element, min, max, label)
    }
}

fn parse_range(value: &str, min: i64, max: i64, label: &str) -> Result<(), String> {
    if value == "*" {
        return Ok(());
    }
    let invalid = || format!("invalid {label} value '{value}'");
    if let Some((lo, hi)) = value.split_once('-') {
        let lo = parse_int(lo).ok_or_else(invalid)?;
        let hi = parse_int(hi).ok_or_else(invalid)?;
        check_range(lo, min, max, label, value)?;
        check_range(hi, min, max, label, value)?;
        // 名字替换后 "SUN-SAT" 是 "7-6"：周日的 7 在区间下界表示 0
        // （`parseRange` 的 DAY_OF_WEEK 特例，回绕区间合法）
        let lo = if label == "day-of-week" && lo == 7 && hi != 7 {
            0
        } else {
            lo
        };
        if lo > hi {
            return Err(format!("{label} range '{value}': minimum exceeds maximum"));
        }
        Ok(())
    } else {
        let number = parse_int(value).ok_or_else(invalid)?;
        check_range(number, min, max, label, value)
    }
}

fn check_range(value: i64, min: i64, max: i64, label: &str, raw: &str) -> Result<(), String> {
    if value < min || value > max {
        Err(format!(
            "{label} value {value} in '{raw}' is out of range {min}-{max}"
        ))
    } else {
        Ok(())
    }
}

/// 日字段：`?` 当 `*`；含 `L`/`W` 时按列表混排 Quartz 形式和位域形式。
fn days_of_month(field: &str) -> Result<(), String> {
    if field == "?" {
        return bits_field("*", 1, 31, "day-of-month");
    }
    if field.contains('L') || field.contains('W') {
        for element in field.split(',') {
            quartz_dom_element(element)?;
        }
        Ok(())
    } else {
        bits_field(field, 1, 31, "day-of-month")
    }
}

fn quartz_dom_element(element: &str) -> Result<(), String> {
    if let Some(index) = element.rfind('L') {
        if index != 0 {
            return Err(format!("unrecognized characters before 'L' in '{element}'"));
        }
        if element == "L" || element == "LW" {
            return Ok(());
        }
        // "L-3"
        if !parse_int(&element[1..]).is_some_and(|offset| offset < 0) {
            return Err(format!("offset in '{element}' should be negative"));
        }
        Ok(())
    } else if let Some(index) = element.rfind('W') {
        if index == 0 {
            return Err(format!("no day-of-month before 'W' in '{element}'"));
        }
        if index != element.len() - 1 {
            return Err(format!("unrecognized characters after 'W' in '{element}'"));
        }
        let day = parse_int(&element[..index])
            .ok_or_else(|| format!("invalid day-of-month '{element}'"))?;
        check_range(day, 1, 31, "day-of-month", element)
    } else {
        let element = if element == "?" { "*" } else { element };
        bits_element(element, 1, 31, "day-of-month")
    }
}

fn month(field: &str) -> Result<(), String> {
    bits_field(&replace_ordinals(field, &MONTHS), 1, 12, "month")
}

/// 周字段：名字先替换成序号；`?` 当 `*`；含 `L`/`#` 时混排 Quartz 和位域。
/// 0 和 7 都是星期日（`checkValidValue` 对 `DAY_OF_WEEK == 0` 放行）。
fn days_of_week(field: &str) -> Result<(), String> {
    let replaced = replace_ordinals(field, &DAYS);
    let field = if replaced == "?" {
        "*"
    } else {
        replaced.as_str()
    };
    if field.contains('L') || field.contains('#') {
        for element in field.split(',') {
            quartz_dow_element(element)?;
        }
        Ok(())
    } else {
        bits_field(field, 0, 7, "day-of-week")
    }
}

fn quartz_dow_element(element: &str) -> Result<(), String> {
    if let Some(index) = element.rfind('L') {
        if index != element.len() - 1 {
            return Err(format!("unrecognized characters after 'L' in '{element}'"));
        }
        if index == 0 {
            return Err(format!("no day-of-week before 'L' in '{element}'"));
        }
        let day = parse_int(&element[..index])
            .ok_or_else(|| format!("invalid day-of-week '{element}'"))?;
        let day = if day == 0 { 7 } else { day };
        check_range(day, 1, 7, "day-of-week", element)
    } else if let Some(index) = element.rfind('#') {
        if index == 0 {
            return Err(format!("no day-of-week before '#' in '{element}'"));
        }
        if index == element.len() - 1 {
            return Err(format!("no ordinal after '#' in '{element}'"));
        }
        let day = parse_int(&element[..index])
            .ok_or_else(|| format!("invalid day-of-week '{element}'"))?;
        let day = if day == 0 { 7 } else { day };
        check_range(day, 1, 7, "day-of-week", element)?;
        let ordinal = parse_int(&element[index + 1..])
            .ok_or_else(|| format!("invalid ordinal in '{element}'"))?;
        if ordinal <= 0 {
            return Err(format!("ordinal in '{element}' must be a positive number"));
        }
        Ok(())
    } else {
        let element = if element == "?" { "*" } else { element };
        bits_element(element, 0, 7, "day-of-week")
    }
}

/// 严格按 `Integer.parseInt`：可选负号 + 十进制数字，不认 `+`、空白、溢出。
fn parse_int(value: &str) -> Option<i64> {
    let (negative, digits) = match value.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, value),
    };
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let mut number: i64 = 0;
    for byte in digits.bytes() {
        number = number.checked_mul(10)?.checked_add((byte - b'0') as i64)?;
        if number > i32::MAX as i64 + 1 {
            return None;
        }
    }
    let number = if negative { -number } else { number };
    (i32::MIN as i64..=i32::MAX as i64)
        .contains(&number)
        .then_some(number)
}

#[cfg(test)]
mod tests {
    use super::validate_cron;

    /// 对照语料：判定来自真实的 spring-context 7.1.0 `CronExpression.parse`
    /// （`V` 合法 / `I` 非法），由
    /// `cron-verify/CronVerify.java` 生成。
    #[test]
    fn matches_spring_parser_on_corpus() {
        for line in include_str!("scheduled_corpus.txt").lines() {
            let (expected, expression) = line.split_once('\t').expect("tab-separated");
            let expected = match expected {
                "V" => Ok(()),
                "I" => Err(String::new()),
                other => panic!("bad corpus line: {line} ({other})"),
            };
            assert_eq!(
                validate_cron(expression).is_ok(),
                expected.is_ok(),
                "expression {expression:?}: expected {expected:?}, got {:?}",
                validate_cron(expression).err()
            );
        }
    }

    #[test]
    fn valid_cron_expressions() {
        for expression in [
            "0 0 * * * *",
            "*/10 * * * * *",
            "0 0 9-17/2 * * MON-FRI",
            "0 0 0 1 1 *",
            "0 0 0 L * ?",
            "0 0 0 LW * ?",
            "0 0 0 L-3 * ?",
            "0 0 0 1W * ?",
            "0 0 0 ? * 6L",
            "0 0 0 ? * FRI#2",
            "0 0 0 ? * 0",
            "0 0 0 ? * 7",
            "0 0 0 ? * SUN-SAT",
            "23 59 23 31 12 FRI",
            "0,15,30,45 * * * * *",
            "0 0 0 1 JAN,JUL ?",
            "  0   0 0 * * *  ",
            "@daily",
            "@Daily",
            "@yearly",
            "5/10 * * * * *",
            "0 0 0 ? SEP *",
            "0 0 0 ? * MON#1",
        ] {
            assert_eq!(
                validate_cron(expression),
                Ok(()),
                "should be valid: {expression}"
            );
        }
    }

    #[test]
    fn invalid_cron_expressions() {
        for expression in [
            // 字段数
            "0 0 * * *",
            "0 0 * * * * *",
            "",
            "   ",
            // 范围
            "60 * * * * *",
            "* 60 * * * *",
            "* * 24 * * *",
            "* * * 32 * *",
            "* * * 0 * *",
            "* * * * 13 *",
            "* * * * 0 *",
            "* * * * * 8",
            // 区间 / 步进
            "5-3 * * * * *",
            "* * 2-1 * * *",
            "*/0 * * * * *",
            "1/-2 * * * * *",
            "1/ * * * * *",
            "-5 * * * * *",
            "--5 * * * * *",
            // 语法
            "a * * * * *",
            "1,,2 * * * * *",
            "*, * * * * *",
            "1-2-3 * * * * *",
            "MONFRI * * * * *",
            "* * * * FOO *",
            "* * * JANUARY * *",
            // ? 只在日/周
            "? * * * * *",
            // Quartz 形式
            "* * * 5L * *",
            "* * * LW-2 * *",
            "* * * W * *",
            "* * * 1W2 * *",
            "* * * ? * 5#",
            "* * * ? * #2",
            "* * * ? * L",
            "* * * ? * 9L",
            // 数字溢出（Integer.parseInt 抛异常）
            "99999999999 * * * * *",
        ] {
            assert!(
                validate_cron(expression).is_err(),
                "should be invalid: {expression}"
            );
        }
    }
}
