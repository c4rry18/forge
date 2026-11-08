use std::path::PathBuf;
use std::path::Path;
use std::collections::HashMap;
use std::env;
#[derive(Debug)]
struct Row<'a> {
    id: &'a str,
    field: HashMap<&'a str,&'a str>,
}
#[derive(Debug)]
struct Database<'a> {
    name: String,
    file: PathBuf,
    rows: Vec<Row<'a>>,
}
mod parse {
    fn parse_command(cmd: String){
        //parse a command  from **cmd** and push the action to execute 
    }
    pub fn execute_final_result(){
        
    }
}
trait Color  where Self: AsRef<str>, {
    fn red(&self) -> String{
        format!("\x1b[31m{}\x1b[0m", self.as_ref())
    }
    fn green(&self) -> String {
        format!("\x1b[32m{}\x1b[0m", self.as_ref())
    }

    fn bold(&self) -> String {
        format!("\x1b[1m{}\x1b[0m", self.as_ref())
    }
    fn blue(&self) -> String{
        format!("\x1b[34m{}\x1b[0m", self.as_ref())
    } 
    fn purple(&self) -> String{
        format!("\x1b[35m{}\x1b[0m", self.as_ref())
    } 
    fn cyan(&self) -> String{
        format!("\x1b[36m{}\x1b[0m", self.as_ref())
    } 
    fn grey(&self) -> String{
        format!("\x1b[37m{}\x1b[0m", self.as_ref())
    }
    fn dark_grey(&self) -> String{
        format!("\x1b[30m{}\x1b[0m", self.as_ref())
    }
    fn yellow(&self) -> String{
        format!("\x1b[33m{}\x1b[0m", self.as_ref())
    }   
}
impl<T: AsRef<str>> Color for T {}

mod userdata {
    use super::*;
    impl Database<'_> {
        pub fn load(target: PathBuf) -> Result<Self,()>{
            if let Some(ext) = target.extension() {
                if let Some(extention) = ext.to_str() {
                    if extention.to_lowercase() != "forge"{
                        println!("YOU NEED TO ENTER A FORGE FILE");
                        return Err(());
                    }else {
                    }    
                }
            }
            //used AI to correct structure of return statement.Used return because i can se it better for developing
            return Ok(Database {
                name: "Test".to_string(),
                file: target,
                rows: vec![
                    Row {
                        id: "Test",
                        field: HashMap::from([
                            ("test", "dummy value"),
                        ]),
                    },
                ],
            });
        }
    }
}
async fn get_args() -> Result<Vec<String>,()>{
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        return Err(())
    }
    Ok(args)
}
// async fn get_requirements(){
//     // collect all to run database(database file)
// }
#[tokio::main]
async fn main() {
    //TODO: Change Color to something nice and use an other Logo ,this one looks like shit
    let logo = r#"                                                                                                                                                 
        
              ________     ____      _______        ______     ___________ 
              |_ ___  |  .'    `.   |_   __ \     /' ___  |    |_   ___  | 
              | |_  \_| /  .--.  \    | |__) |   / .'   \_|      | |_  \_|
              |  _|     | |    | |    |  __ /    | |    ____     |  _|  _ 
             _| |_      \  `--'  /   _| |  \ \   \ `.___] _|    _| |___/ | 
            |_____|      `.____.'   |____| |___|  \______/     |_________| 
         
         "#.bold().purple();
    print!("{}",logo);
    let args = get_args().await;
    ///? if it doesn't find any args,it will print it 
    if args == Err(()){
        println!("no arguments!"); 
    }else {
           
    }
}

