use std::{env, process};
use minigrep::Minigrep;




fn main(){


   let  args  = env::args();

   let mini =   Minigrep::build(args).unwrap_or_else(|error| {
      println!("{error}");
      process::exit(1);
   });


   let result = mini.search().unwrap_or_else(|err| {
     println!("Error while searching: {err}");
      process::exit(1);
   });

   
   for result in result{
    println!("{result}");
   }


}

// $Env:IGNORE_CASE=1; cargo run -- to poem.txt
// Remove-Item Env:IGNORE_CASE
