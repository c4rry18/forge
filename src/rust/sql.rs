use rusqlite::{Connection, Result};
//use crate::backend::{CommandForBackend};

pub fn save_user_in_sqldatabank() -> Result<Vec<(i64,String)>> {
    let conn = Connection::open("/home/justadev/projekts/forge/src/SQL/DATABASE_FILES/Users.db")?;

    // read MainUser Files
    let schema = std::fs::read_to_string("/home/justadev/projekts/forge/src/SQL/Main_User_accounts.sql")
        .expect("couldn't open the MainUserAccounts File");

    conn.execute_batch(&schema)?;

    // Fügt einen Nutzer ein.
    conn.execute(
        "INSERT INTO User_logins (name) VALUES (?1)",
        ["Leonski"],
    )?;

    // Liest die Nutzer aus und gibt sie im Terminal aus.
    let mut stmt = conn.prepare("SELECT id, name FROM User_logins")?;
    let users: Vec<(i64,String)> = stmt.query_map([], |row| {
        Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
    })?.collect::<Result<_,_>>()?;
    Ok(users)
}
