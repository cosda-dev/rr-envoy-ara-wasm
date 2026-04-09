use regex::Regex;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Critical,
    High,
    Medium,
}

pub struct Rule {
    pub name: &'static str,
    pub pattern: Regex,
    pub severity: Severity,
}

pub fn rules() -> Vec<Rule> {
    vec![
        Rule {
            name: "std_usage",
            pattern: Regex::new(r"\bstd::").expect("regex"),
            severity: Severity::Critical,
        },
        Rule {
            name: "println_macro",
            pattern: Regex::new(r"println!").expect("regex"),
            severity: Severity::High,
        },
        Rule {
            name: "format_macro",
            pattern: Regex::new(r"format!").expect("regex"),
            severity: Severity::High,
        },
        Rule {
            name: "float_usage",
            pattern: Regex::new(r"\bf(32|64)\b").expect("regex"),
            severity: Severity::Critical,
        },
        Rule {
            name: "powf_usage",
            pattern: Regex::new(r"\bpowf\b").expect("regex"),
            severity: Severity::Critical,
        },
        Rule {
            name: "nondeterministic_time",
            pattern: Regex::new(r"\bSystemTime\b").expect("regex"),
            severity: Severity::Critical,
        },
        Rule {
            name: "random_usage",
            pattern: Regex::new(r"\brand::").expect("regex"),
            severity: Severity::Critical,
        },
        Rule {
            name: "debug_macro",
            pattern: Regex::new(r"(dbg!|todo!|unimplemented!)").expect("regex"),
            severity: Severity::Medium,
        },
    ]
}
