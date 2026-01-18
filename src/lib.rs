use std::{env, error::Error, fs};

#[cfg(test)]
mod test;

#[derive(Debug)]
pub struct Config<'a> {
    pub query: &'a String,
    pub file_path: &'a String,
}

impl<'a> Config<'a> {
    pub fn build(args: &'a [String]) -> Result<Config<'a>, &'a str> {
        if args.len() < 3 {
            return Err("Need 2 arguments");
        }

        Ok(Config {
            query: &args[1],
            file_path: &args[2],
        })
    }

    pub fn read_file(&self) -> Result<String, Box<dyn Error>> {
        let data = fs::read_to_string(self.file_path)?;
        Ok(data)
    }

    pub fn sensitive_search<'b>(&self, data: &'b str) -> Vec<&'b str> {
        data.lines()
            .filter(|line| line.contains(self.query))
            .collect()
    }

    pub fn insensitive_search(&self, data: &'a String) -> Vec<&str> {
        let mut result: Vec<&str> = vec![];
        let lowercased_query = self.query.to_lowercase();

        for line in data.lines() {
            if line.to_lowercase().contains(&lowercased_query) {
                result.push(line);
            }
        }

        result
    }
}

pub fn search(config: Config) -> Result<(), Box<dyn Error>> {
    let content = config.read_file()?;
    let ignore_case = env::var("IGNORE_CASE").is_ok();

    if ignore_case {
        println!(
            "Insensitive Search: {:?}",
            config.insensitive_search(&content)
        );
    } else {
        println!("Sensitive Search: {:?}", config.sensitive_search(&content));
    }

    Ok(())
}
