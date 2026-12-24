pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut results = Vec::new();

    for line in contents.lines() {
        if line.contains(query) {
            results.push(line);
        }
    }

    return results;
}


pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut results = Vec::new();

    for line in contents.lines() {
        if line.to_lowercase().contains(&query.to_lowercase()) {
            results.push(line);
        }
    }

    return results;
}



#[cfg(test)]
mod tests {
    use super::*;

    
    #[test]
    fn case_sensitive() {
        let query = "bar";
        let contents = "\
Programming:
foobar, baz, quuz.
Pick three.
BarBaz.";

        assert_eq!(
            vec!["foobar, baz, quuz."],
            search(query, contents),
        );
    }

    #[test]
    fn case_insensitive() {
        let query = "fOobAR";
        let contents = "\
Programming:
foobar, baz, quuz.
Pick three.
FooBarBaz.
        ";

        assert_eq!(
            vec!["foobar, baz, quuz.", "FooBarBaz."],
            search_case_insensitive(query, contents),
        );
    }

}