use std::collections::HashMap;
use std::path::Path;
use regex::Regex;
use once_cell::sync::Lazy;
use std::sync::RwLock;

#[derive(Debug, Clone)]
pub enum PatternType {
    Glob(String),
    Regex(String),
    Extension(String),
    Exact(String),
}

#[derive(Debug, Clone)]
pub struct Pattern {
    pub pattern_type: PatternType,
    pub include: bool,
    pub priority: i32,
}

#[derive(Debug, Clone)]
pub struct PatternMatcher {
    patterns: Vec<Pattern>,
    compiled_cache: HashMap<String, CompiledPattern>,
}

#[derive(Debug, Clone)]
enum CompiledPattern {
    Regex(Regex),
    Glob(glob::Pattern),
    Simple(String),
}

// Global cache for expensive pattern compilations
static PATTERN_CACHE: Lazy<RwLock<HashMap<String, CompiledPattern>>> = Lazy::new(|| {
    RwLock::new(HashMap::new())
});

impl PatternMatcher {
    pub fn new() -> Self {
        Self {
            patterns: Vec::new(),
            compiled_cache: HashMap::new(),
        }
    }

    pub fn add_pattern(&mut self, pattern: Pattern) {
        self.patterns.push(pattern);
        // Sort by priority (higher first)
        self.patterns.sort_by(|a, b| b.priority.cmp(&a.priority));
    }

    pub fn should_include<P: AsRef<Path>>(&mut self, path: P) -> bool {
        let path = path.as_ref();
        let path_str = path.to_string_lossy();
        
        // Default to include if no patterns
        if self.patterns.is_empty() {
            return true;
        }

        // Find the highest priority matching pattern
        for pattern in &self.patterns {
            if self.matches_pattern(pattern, &path_str) {
                return pattern.include;
            }
        }

        // Default behavior: include if no explicit exclusion
        true
    }

    fn matches_pattern(&mut self, pattern: &Pattern, path: &str) -> bool {
        match &pattern.pattern_type {
            PatternType::Exact(exact) => path == exact,
            PatternType::Extension(ext) => {
                path.ends_with(&format!(".{}", ext))
            },
            PatternType::Glob(glob_pattern) => {
                self.match_glob(glob_pattern, path)
            },
            PatternType::Regex(regex_pattern) => {
                self.match_regex(regex_pattern, path)
            },
        }
    }

    fn match_glob(&mut self, pattern: &str, path: &str) -> bool {
        // Try local cache first
        if let Some(compiled) = self.compiled_cache.get(pattern) {
            if let CompiledPattern::Glob(glob) = compiled {
                return glob.matches(path);
            }
        }

        // Try global cache
        if let Ok(cache) = PATTERN_CACHE.read() {
            if let Some(compiled) = cache.get(pattern) {
                if let CompiledPattern::Glob(glob) = compiled {
                    // Store in local cache for faster access
                    self.compiled_cache.insert(pattern.to_string(), compiled.clone());
                    return glob.matches(path);
                }
            }
        }

        // Compile and cache
        match glob::Pattern::new(pattern) {
            Ok(compiled_glob) => {
                let compiled = CompiledPattern::Glob(compiled_glob.clone());
                
                // Store in both caches
                self.compiled_cache.insert(pattern.to_string(), compiled.clone());
                if let Ok(mut cache) = PATTERN_CACHE.write() {
                    cache.insert(pattern.to_string(), compiled);
                }
                
                compiled_glob.matches(path)
            },
            Err(_) => false,
        }
    }

    fn match_regex(&mut self, pattern: &str, path: &str) -> bool {
        // Try local cache first
        if let Some(compiled) = self.compiled_cache.get(pattern) {
            if let CompiledPattern::Regex(regex) = compiled {
                return regex.is_match(path);
            }
        }

        // Try global cache
        if let Ok(cache) = PATTERN_CACHE.read() {
            if let Some(compiled) = cache.get(pattern) {
                if let CompiledPattern::Regex(regex) = compiled {
                    // Store in local cache for faster access
                    self.compiled_cache.insert(pattern.to_string(), compiled.clone());
                    return regex.is_match(path);
                }
            }
        }

        // Compile and cache
        match Regex::new(pattern) {
            Ok(compiled_regex) => {
                let compiled = CompiledPattern::Regex(compiled_regex.clone());
                
                // Store in both caches
                self.compiled_cache.insert(pattern.to_string(), compiled.clone());
                if let Ok(mut cache) = PATTERN_CACHE.write() {
                    cache.insert(pattern.to_string(), compiled);
                }
                
                compiled_regex.is_match(path)
            },
            Err(_) => false,
        }
    }

    pub fn filter_paths<P: AsRef<Path>>(&mut self, paths: Vec<P>) -> Vec<P> {
        paths.into_iter()
            .filter(|path| self.should_include(path))
            .collect()
    }

    pub fn get_pattern_count(&self) -> usize {
        self.patterns.len()
    }

    pub fn clear_cache(&mut self) {
        self.compiled_cache.clear();
        if let Ok(mut cache) = PATTERN_CACHE.write() {
            cache.clear();
        }
    }

    // Lazy evaluation for batch operations
    pub fn create_filter<'a>(&'a mut self) -> impl FnMut(&Path) -> bool + 'a {
        move |path| self.should_include(path)
    }
}