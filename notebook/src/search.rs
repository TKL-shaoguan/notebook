//! 查找算法（按字符下标返回匹配区间）。

use std::ops::Range;

/// 在文本中查找全部匹配，结果按字符下标给出。
pub fn find_all(text: &str, query: &str, match_case: bool) -> Vec<Range<usize>> {
    if query.is_empty() {
        return Vec::new();
    }
    let hay: Vec<char> = text.chars().collect();
    if match_case {
        let needle: Vec<char> = query.chars().collect();
        return scan(&hay, &needle);
    }
    let folded_hay: Vec<char> = hay.iter().flat_map(|c| c.to_lowercase()).collect();
    let folded_needle: Vec<char> = query.chars().flat_map(|c| c.to_lowercase()).collect();
    if folded_hay.len() != hay.len() || folded_needle.len() != query.chars().count() {
        // 大小写折叠改变了长度（例如德语 ß），退化为逐字符忽略大小写比较。
        let needle: Vec<char> = query.chars().collect();
        let mut matches = Vec::new();
        let mut index = 0usize;
        while index + needle.len() <= hay.len() {
            let hit = hay[index..index + needle.len()]
                .iter()
                .zip(&needle)
                .all(|(a, b)| chars_eq_ignore_case(*a, *b));
            if hit {
                matches.push(index..index + needle.len());
                index += needle.len();
            } else {
                index += 1;
            }
        }
        return matches;
    }
    scan(&folded_hay, &folded_needle)
}

fn scan(hay: &[char], needle: &[char]) -> Vec<Range<usize>> {
    let mut matches = Vec::new();
    if needle.is_empty() {
        return matches;
    }
    let mut index = 0usize;
    while index + needle.len() <= hay.len() {
        if hay[index..index + needle.len()] == *needle {
            matches.push(index..index + needle.len());
            index += needle.len();
        } else {
            index += 1;
        }
    }
    matches
}

fn chars_eq_ignore_case(a: char, b: char) -> bool {
    let mut lower_a = a.to_lowercase();
    let mut lower_b = b.to_lowercase();
    match (
        lower_a.next(),
        lower_b.next(),
        lower_a.next(),
        lower_b.next(),
    ) {
        (Some(x), Some(y), None, None) => x == y,
        _ => a == b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_overlapping_free_matches() {
        let text = "The quick brown fox. The THE the.";
        let found = find_all(text, "the", false);
        assert_eq!(found.len(), 4);
        assert_eq!(found[0], 0..3);
    }

    #[test]
    fn respects_match_case() {
        let text = "The the THE";
        assert_eq!(find_all(text, "the", true), vec![4..7]);
        assert_eq!(find_all(text, "The", true), vec![0..3]);
    }

    #[test]
    fn works_with_chinese() {
        let text = "记事本示例，记事本测试";
        let found = find_all(text, "记事本", true);
        assert_eq!(found, vec![0..3, 6..9]);
    }

    #[test]
    fn empty_query_matches_nothing() {
        assert!(find_all("abc", "", false).is_empty());
    }
}
