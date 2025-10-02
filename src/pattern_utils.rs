use crate::patterns::{Pattern, PatternType, PatternMatcher};
use std::path::Path;
use std::collections::HashSet;

/// Utility functions for pattern operations and optimizations

#[derive(Debug, Clone)]
pub struct PatternStats {
    pub total_patterns: usize,
    pub include_patterns: usize,
    pub exclude_patterns: usize,
    pub regex_patterns: usize,
    pub glob_patterns: usize,
    pub extension_patterns: usize,
    pub exact_patterns: usize,
}

pub fn analyze_patterns(matcher: &PatternMatcher) -> PatternStats {
    let patterns = &matcher.patterns;
    
    PatternStats {
        total_patterns: patterns.len(),
        include_patterns: patterns.iter().filter(|p| p.include).count(),
        exclude_patterns: patterns.iter().filter(|p| !p.include).count(),
        regex_patterns: patterns.iter().filter(|p| matches!(p.pattern_type, PatternType::Regex(_))).count(),
        glob_patterns: patterns.iter().filter(|p| matches!(p.pattern_type, PatternType::Glob(_))).count(),
        extension_patterns: patterns.iter().filter(|p| matches!(p.pattern_type, PatternType::Extension(_))).count(),
        exact_patterns: patterns.iter().filter(|p| matches!(p.pattern_type, PatternType::Exact(_))).count(),
    }
}

/// Optimize pattern order based on expected performance
pub fn optimize_pattern_order(patterns: &mut Vec<Pattern>) {
    patterns.sort_by(|a, b| {
        // First sort by priority
        let priority_cmp = b.priority.cmp(&a.priority);
        if priority_cmp != std::cmp::Ordering::Equal {
            return priority_cmp;
        }
        
        // Then by performance characteristics
        let a_weight = pattern_performance_weight(&a.pattern_type);
        let b_weight = pattern_performance_weight(&b.pattern_type);
        a_weight.cmp(&b_weight)
    });
}

fn pattern_performance_weight(pattern_type: &PatternType) -> u8 {
    match pattern_type {
        PatternType::Exact(_) => 1,      // Fastest
        PatternType::Extension(_) => 2,   // Very fast
        PatternType::Glob(_) => 3,        // Moderate
        PatternType::Regex(_) => 4,       // Potentially slowest
    }
}

/// Check for conflicting patterns that might cause unexpected behavior
pub fn detect_pattern_conflicts(patterns: &[Pattern]) -> Vec<String> {
    let mut warnings = Vec::new();
    
    // Check for contradictory patterns
    for (i, pattern_a) in patterns.iter().enumerate() {
        for pattern_b in patterns.iter().skip(i + 1) {
            if pattern_a.priority == pattern_b.priority {
                if patterns_overlap(&pattern_a.pattern_type, &pattern_b.pattern_type) {
                    if pattern_a.include != pattern_b.include {
                        warnings.push(format!(
                            "Conflicting patterns with same priority: {:?} vs {:?}",
                            pattern_a.pattern_type, pattern_b.pattern_type
                        ));
                    }
                }
            }
        }
    }
    
    warnings
}

fn patterns_overlap(pattern_a: &PatternType, pattern_b: &PatternType) -> bool {
    match (pattern_a, pattern_b) {
        (PatternType::Exact(a), PatternType::Exact(b)) => a == b,
        (PatternType::Extension(a), PatternType::Extension(b)) => a == b,
        // For glob and regex, we'd need more sophisticated analysis
        // For now, assume they might overlap
        (PatternType::Glob(_), _) | (_, PatternType::Glob(_)) => true,
        (PatternType::Regex(_), _) | (_, PatternType::Regex(_)) => true,
        _ => false,
    }
}

/// Extract unique file extensions from a list of paths
pub fn extract_extensions<P: AsRef<Path>>(paths: &[P]) -> HashSet<String> {
    paths.iter()
        .filter_map(|path| {
            path.as_ref()
                .extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| ext.to_lowercase())
        })
        .collect()
}

/// Create common patterns for typical use cases
pub fn create_common_patterns() -> Vec<Pattern> {
    vec![
        // System files (exclude)
        Pattern {
            pattern_type: PatternType::Glob(".*".to_string()),
            include: false,
            priority: 100,
        },
        Pattern {
            pattern_type: PatternType::Exact("Thumbs.db".to_string()),
            include: false,
            priority: 100,
        },
        Pattern {
            pattern_type: PatternType::Exact(".DS_Store".to_string()),
            include: false,
            priority: 100,
        },
        // Temporary files (exclude)
        Pattern {
            pattern_type: PatternType::Glob("*.tmp".to_string()),
            include: false,
            priority: 90,
        },
        Pattern {
            pattern_type: PatternType::Glob("*~".to_string()),
            include: false,
            priority: 90,
        },
        // Build artifacts (exclude)
        Pattern {
            pattern_type: PatternType::Glob("target/**".to_string()),
            include: false,
            priority: 80,
        },
        Pattern {
            pattern_type: PatternType::Glob("node_modules/**".to_string()),
            include: false,
            priority: 80,
        },
    ]
}

/// Benchmark pattern matching performance
#[cfg(test)]
pub fn benchmark_pattern_performance<P: AsRef<Path>>(
    matcher: &mut PatternMatcher,
    test_paths: &[P],
    iterations: usize,
) -> std::time::Duration {
    let start = std::time::Instant::now();
    
    for _ in 0..iterations {
        for path in test_paths {
            matcher.should_include(path);
        }
    }
    
    start.elapsed()
}