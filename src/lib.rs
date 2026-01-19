use std::{env, fs, io};
#[allow(unused_variables)]
pub struct Minigrep {
    query: String,
    path: String,
    ignore_case: bool,
}

impl Minigrep {
    pub fn build(mut args: env::Args) -> Result<Minigrep, &'static str> {
        args.next();

        let query = match args.next() {
            Some(val) => val,
            None => return Err("Query String is not Provided"),
        };

        let path = match args.next() {
            Some(val) => val,
            None => return Err("File Path is not Provided"),
        };

        let ignore_case = env::var("IGNORE_CASE").is_ok();

        Ok(Minigrep {
            query,
            path,
            ignore_case,
        })
    }

    fn sensitive_search(&self) -> Result<Vec<String>, io::Error> {
        let content = fs::read_to_string(&self.path)?;

        let ans = content
            .lines()
            .filter(|line| line.contains(&self.query))
            .map(|line| line.to_string())
            .collect();

        Ok(ans)
    }

    fn insensitive_search(&self) -> Result<Vec<String>, io::Error> {
        let content = fs::read_to_string(&self.path)?;
        let lowercased_query = self.query.to_lowercase();

        let ans = content
            .lines()
            .filter(|line| line.contains(&lowercased_query))
            .map(|line| line.to_string())
            .collect();

        Ok(ans)
    }

    pub fn search(&self) -> Result<Vec<String>, io::Error> {
        let ans;

        if self.ignore_case {
            ans = match self.insensitive_search() {
                Ok(val) => val,
                Err(err) => return Err(err),
            }
        } else {
            ans = match self.sensitive_search() {
                Ok(val) => val,
                Err(err) => return Err(err),
            }
        }

        Ok(ans)
    }
}
