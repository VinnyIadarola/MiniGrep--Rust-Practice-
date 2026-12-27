
pub fn search<'a>(query: &str, contents: &'a str) -> impl Iterator<Item = &'a str> {
    return contents
        .lines()
        .filter(move |line| line.contains(query));
    }


pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> impl Iterator<Item = &'a str> {
    let query = query.to_lowercase();
    
    return contents
        .lines()
        .filter(move |line| line.to_lowercase().contains(&query.to_lowercase()));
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
            search(query, contents).collect::<Vec<&str>>(),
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
            search_case_insensitive(query, contents).collect::<Vec<&str>>(),
        );
    }

}