use std::path::{Path, PathBuf};
use crate::error::SyncError;

/// Common pattern matching utilities shared across modules
pub struct PatternMatcher {
    patterns: Vec<CompiledPattern>,
}

#[derive(Debug, Clone)]
pub struct CompiledPattern {
    pub raw: String,
    pub regex: regex::Regex,
    pub is_negative: bool,
    pub priority: i32,
}

impl PatternMatcher {
    pub fn new() -> Self {
        Self {
            patterns: Vec::new(),
        }
    }

    pub fn add_pattern(&mut self, pattern: &str, priority: i32) -> Result<(), SyncError> {
        let is_negative = pattern.starts_with('!');
        let clean_pattern = if is_negative {
            &pattern[1..]
        } else {
            pattern
        };

        let regex_pattern = self.glob_to_regex(clean_pattern)?;
        let compiled = regex::Regex::new(&regex_pattern)
            .map_err(|e| SyncError::PatternError(format!("Invalid regex: {}", e)))?;

        self.patterns.push(CompiledPattern {
            raw: pattern.to_string(),
            regex: compiled,
            is_negative,
            priority,
        });

        // Sort by priority (higher priority first)
        self.patterns.sort_by(|a, b| b.priority.cmp(&a.priority));
        Ok(())
    }

    pub fn matches(&self, path: &Path) -> bool {
        let path_str = path.to_string_lossy();
        let mut matched = false;

        for pattern in &self.patterns {
            if pattern.regex.is_match(&path_str) {
                if pattern.is_negative {
                    return false;
                }
                matched = true;
            }
        }

        matched
    }

    pub fn get_matching_patterns(&self, path: &Path) -> Vec<&CompiledPattern> {
        let path_str = path.to_string_lossy();
        self.patterns
            .iter()
            .filter(|pattern| pattern.regex.is_match(&path_str))
            .collect()
    }

    fn glob_to_regex(&self, glob: &str) -> Result<String, SyncError> {
        let mut regex = String::from("^");
        let mut chars = glob.chars().peekable();

        while let Some(c) = chars.next() {
            match c {
                '*' => {
                    if chars.peek() == Some(&'*') {
                        chars.next(); // consume second '*'
                        if chars.peek() == Some(&'/') {
                            chars.next(); // consume '/'
                            regex.push_str("(?:.*/)?")
                        } else {
                            regex.push_str(".*")
                        }
                    } else {
                        regex.push_str("[^/]*")
                    }
                }
                '?' => regex.push_str("[^/]"),
                '[' => {
                    regex.push('[');
                    while let Some(c) = chars.next() {
                        if c == ']' {
                            regex.push(']');
                            break;
                        }
                        if c == '\\' {
                            regex.push('\\');
                            if let Some(escaped) = chars.next() {
                                regex.push(escaped);
                            }
                        } else {
                            regex.push(c);
                        }
                    }
                }
                '\\' => {
                    regex.push('\\');
                    if let Some(escaped) = chars.next() {
                        regex.push(escaped);
                    }
                }
                c if "^$(){}|+.".contains(c) => {
                    regex.push('\\');
                    regex.push(c);
                }
                c => regex.push(c),
            }
        }

        regex.push('$');
        Ok(regex)
    }

    pub fn clear(&mut self) {
        self.patterns.clear();
    }

    pub fn pattern_count(&self) -> usize {
        self.patterns.len()
    }
}

/// Utility functions for path operations
pub fn normalize_path(path: &Path) -> PathBuf {
    let mut components = Vec::new();
    
    for component in path.components() {
        match component {
            std::path::Component::Normal(name) => {
                components.push(name);
            }
            std::path::Component::ParentDir => {
                components.pop();
            }
            std::path::Component::CurDir => {
                // Skip current directory references
            }
            _ => {
                // Keep root and prefix components as-is
                components.clear();
                components.push(component.as_os_str());
            }
        }
    }
    
    components.iter().collect()
}

/// Check if a path is within allowed boundaries
pub fn is_path_safe(path: &Path, base: &Path) -> bool {
    match path.canonicalize() {
        Ok(canonical) => {
            match base.canonicalize() {
                Ok(canonical_base) => canonical.starts_with(canonical_base),
                Err(_) => false,
            }
        }
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn test_simple_glob() {
        let mut matcher = PatternMatcher::new();
        matcher.add_pattern("*.txt", 0).unwrap();
        
        assert!(matcher.matches(Path::new("file.txt")));
        assert!(!matcher.matches(Path::new("file.rs")));
    }

    #[test]
    fn test_negative_pattern() {
        let mut matcher = PatternMatcher::new();
        matcher.add_pattern("*", 0).unwrap();
        matcher.add_pattern("!*.log", 1).unwrap();
        
        assert!(matcher.matches(Path::new("file.txt")));
        assert!(!matcher.matches(Path::new("error.log")));
    }

    #[test]
    fn test_path_normalization() {
        let path = Path::new("./dir/../file.txt");
        let normalized = normalize_path(path);
        assert_eq!(normalized, Path::new("file.txt"));
    }
}