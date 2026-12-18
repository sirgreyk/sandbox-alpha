use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{self, Read};

/// Counts word frequencies in a file or stdin and prints the top N.
fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let top: usize = args
        .iter()
        .position(|a| a == "--top")
        .and_then(|i| args.get(i + 1))
        .and_then(|n| n.parse().ok())
        .unwrap_or(10);

    let text = match args.get(1).filter(|a| !a.starts_with("--")) {
        Some(path) => fs::read_to_string(path)?,
        None => {
            let mut buf = String::new();
            io::stdin().read_to_string(&mut buf)?;
            buf
        }
    };

    for (word, count) in top_words(&text, top) {
        println!("{count:>6}  {word}");
    }
    Ok(())
}

fn top_words(text: &str, n: usize) -> Vec<(String, usize)> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for word in text
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|w| !w.is_empty())
    {
        *counts.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    sorted.truncate(n);
    sorted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_case_insensitive() {
        let r = top_words("The cat and the hat", 1);
        assert_eq!(r, vec![("the".to_string(), 2)]);
    }

    #[test]
    fn empty_input() {
        assert!(top_words("", 5).is_empty());
    }
}
