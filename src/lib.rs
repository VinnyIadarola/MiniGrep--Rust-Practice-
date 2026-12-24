pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut results = Vec::new();

    for line in contents.lines() {
        if line.contains(query) {
            results.push(line);
        }
    }

    return results;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_result() {
        let query = "bar";
        let contents = "\
Programming:
foobar, baz, quuz.
Pick three.
        ";

        assert_eq!(
            vec!["foobar, baz, quuz."],
            search(query, contents),
        );
    }
}