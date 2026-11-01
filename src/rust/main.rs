mod backend;
mod sql;
use std::error::Error;

fn main() ->Result<(),Box<dyn Error>>{
    #[warn(dead_code)]
    let result_from_backend = match backend::get_request_from_frontend(){
        Ok(res) => res,
        Err(err) => return Err(err),
    };
    let sql_result = sql::save_user_in_sqldatabank();

    println!("backend:{:?};SQL:{:?}",result_from_backend,sql_result);
    Ok(())
    
}
