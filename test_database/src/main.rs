use std::path::PathBuf;
use std::collections::HashMap;
use std::env;
struct Row<'a> {
    id: &'a str,
    field: HashMap<&'a str,&'a str>,
}
#[derive(Debug)]
struct Database {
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
mod userdata{
    use super::*;
    impl Database {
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
fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("please give a path as argument");
    }else {

    }
}
