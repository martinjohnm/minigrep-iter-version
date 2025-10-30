


pub fn search<'a>(query : &str, contents: &'a str) -> impl Iterator<Item = &'a str> {

    contents
        .lines()
        .filter(move |line| line.contains(&query))
        
}

pub fn search_case_insensitive<'a>(query : &str, contents: &'a str) -> impl Iterator<Item = &'a str> {

    contents
        .lines()
        .filter(move |line| line.to_lowercase().contains(&query.to_lowercase()))
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_sensitive() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Duct tape.";

        let mut search_result = vec![];
        for res in search(query, contents) {
            search_result.push(res);
        }
        assert_eq!(vec!["safe, fast, productive."], search_result);
    }

    #[test]
    fn case_insensitive() {
        let query = "rUST";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Trust me.";

        let mut search_result = vec![];
            for res in search_case_insensitive(query, contents) {
                search_result.push(res);
            }
        assert_eq!(vec!["Rust:", "Trust me."], search_result);
    }
}