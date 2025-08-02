use std::path::Path;
use std::collections::HashMap;
use regex::Regex;
use crate::error::SyncError;

/// Trait for pattern matching implementations
pub trait PatternMatcher {
    fn matches(&self, path: &Path) -> bool;
    fn is_excluded(&self, path: &Path) -> bool;
}

#[derive(Debug, Clone)]
pub struct GlobPattern {
    pub pattern: String,
    pub is_exclude: bool,
    regex: Regex,
}

impl GlobPattern {
    pub fn new(pattern: String, is_exclude: bool) -> Result<Self, SyncError> {
        let regex_pattern = glob_to_regex(&pattern)?;
        let regex = Regex::new(&regex_pattern)
            .map_err(|e| SyncError::InvalidPattern(format!("Invalid regex: {}", e)))?;
        
        Ok(GlobPattern {
            pattern,
            is_exclude,
            regex,
        })
    }
}

impl PatternMatcher for GlobPattern {
    fn matches(&self, path: &Path) -> bool {
        let path_str = path.to_string_lossy();
        self.regex.is_match(&path_str)
    }
    
    fn is_excluded(&self, path: &Path) -> bool {
        self.is_exclude && self.matches(path)
    }
}

#[derive(Debug, Clone)]
pub struct PatternSet {
    patterns: Vec<GlobPattern>,
    cache: HashMap<String, bool>,
}

impl PatternSet {
    pub fn new() -> Self {
        PatternSet {
            patterns: Vec::new(),
            cache: HashMap::new(),
        }
    }
    
    pub fn add_pattern(&mut self, pattern: String, is_exclude: bool) -> Result<(), SyncError> {
        let glob_pattern = GlobPattern::new(pattern, is_exclude)?;
        self.patterns.push(glob_pattern);
        self.cache.clear(); // Invalidate cache
        Ok(())
    }
    
    pub fn should_sync(&mut self, path: &Path) -> bool {
        let path_str = path.to_string_lossy().into_owned();
        
        if let Some(&cached_result) = self.cache.get(&path_str) {
            return cached_result;
        }
        
        let result = self.evaluate_path(path);
        self.cache.insert(path_str, result);
        result
    }
    
    fn evaluate_path(&self, path: &Path) -> bool {
        let mut include = false;
        let mut exclude = false;
        
        for pattern in &self.patterns {
            if pattern.matches(path) {
                if pattern.is_exclude {
                    exclude = true;
                } else {
                    include = true;
                }
            }
        }
        
        // If no include patterns match, default to include
        // If any exclude pattern matches, exclude
        let has_include_patterns = self.patterns.iter().any(|p| !p.is_exclude);
        
        if has_include_patterns {
            include && !exclude
        } else {
            !exclude
        }
    }
    
    pub fn clear_cache(&mut self) {
        self.cache.clear();
    }
    
    pub fn pattern_count(&self) -> usize {
        self.patterns.len()
    }
}

impl PatternMatcher for PatternSet {
    fn matches(&self, path: &Path) -> bool {
        self.patterns.iter().any(|p| p.matches(path))
    }
    
    fn is_excluded(&self, path: &Path) -> bool {
        self.patterns.iter().any(|p| p.is_excluded(path))
    }
}

fn glob_to_regex(glob: &str) -> Result<String, SyncError> {
    let mut regex = String::new();
    let mut chars = glob.chars().peekable();
    
    regex.push('^');
    
    while let Some(c) = chars.next() {
        match c {
            '*' => {
                if chars.peek() == Some(&'*') {
                    chars.next(); // consume second *
                    if chars.peek() == Some(&'/') {
                        chars.next(); // consume /
                        regex.push_str("(?:.*/)?")
                    } else {
                        regex.push_str(".*");
                    }
                } else {
                    regex.push_str("[^/]*");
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
                    regex.push(c);
                }
            }
            '.' | '(' | ')' | '+' | '^' | '$' | '{' | '}' | '|' => {
                regex.push('\\');
                regex.push(c);
            }
            _ => regex.push(c),
        }
    }
    
    regex.push('$');
    Ok(regex)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    
    #[test]
    fn test_glob_pattern_matching() {
        let pattern = GlobPattern::new("*.txt".to_string(), false).unwrap();
        assert!(pattern.matches(&PathBuf::from("file.txt")));
        assert!(!pattern.matches(&PathBuf::from("file.rs")));
    }
    
    #[test]
    fn test_pattern_set_evaluation() {
        let mut set = PatternSet::new();
        set.add_pattern("*.txt".to_string(), false).unwrap();
        set.add_pattern("*.tmp".to_string(), true).unwrap();
        
        assert!(set.should_sync(&PathBuf::from("file.txt")));
        assert!(!set.should_sync(&PathBuf::from("temp.tmp")));
        assert!(!set.should_sync(&PathBuf::from("file.rs")));
    }
}