
pub fn search<'a>(query: &'a str, contents: &'a str, ignore_case: bool) -> impl Iterator<Item = &'a str> {

    let str_transform = if !ignore_case {
        |s: &str| {s.to_string()}
    } else {
        |s: &str| {s.to_lowercase()}
    }; 


    let query = str_transform(query);

    return contents
            .lines()
            .filter(move |line: &&str| str_transform(line).contains(&query));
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
            search(query, contents, false).collect::<Vec<&str>>(),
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
            search(query, contents, true).collect::<Vec<&str>>(),
        );
    }

}