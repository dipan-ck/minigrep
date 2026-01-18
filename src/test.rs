use super::*;

#[test]
fn build_fails_when_not_enough_args() {
    let args = vec!["program".to_string(), "query".to_string()];

    let result = Config::build(&args);

    assert!(result.is_err());
}


#[test]
fn build_succeeds_with_valid_args() {
    let args = vec![
        "program".to_string(),
        "query".to_string(),
        "file.txt".to_string(),
    ];

    let config = Config::build(&args).unwrap();

    assert_eq!(config.query, "query");
    assert_eq!(config.file_path, "file.txt");
}


// #[test]
// fn test_search(){

//     let args = vec!["file path".to_string(), "dreary".to_string(), "poem.txt".to_string()];
//    let config = Config::build(&args).unwrap();

//    asser

// }