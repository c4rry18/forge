use axum::{
    Json, Router, http::{HeaderValue, Method, header, request}, routing::post,
};
use serde::Deserialize;
use serde::Serialize;
use tower_http::cors::{AllowOrigin, CorsLayer};
use reqwest::Client;
#[derive(Debug,Deserialize, Serialize)]
struct Request {
    name: String,
    date: String,
    input: String,
    command: CommandForBackend,
}
#[derive(Debug, Deserialize, Serialize)]
pub enum CommandForBackend {
    Add,
    Remove,
    Return,
    ListRightsOfUser,
    none,
}
async fn receive_request(Json(request): Json<Request>) -> String{
    println!("recieved,{:?} on the {:?} with input {:?} with command {:?}",request.name,request.date,request.input,request.command);
    format!("{},{},{},{:?}",request.name,request.date,request.input,request.command)
}
#[tokio::main]
pub async fn get_request_from_frontend() -> Result<(),Box<dyn std::error::Error>>{
    let allow_origin = [
        "http://localhost:5173".parse::<HeaderValue>().unwrap(),
        "http://127.0.0.1:5173".parse::<HeaderValue>().unwrap(),
    ];
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(allow_origin))
        .allow_methods([Method::POST, Method::OPTIONS])
        .allow_headers([header::CONTENT_TYPE]);
    let app = Router::new()
        .route("/backend", post(receive_request))
        .layer(cors);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .map_err(|e| format!("error while binding adress:{}",e))?;

    println!("backend receives data from 127.0.0.1:3000");
    axum::serve(listener, app).await?;
    //use response to frontend to send a response to the frontend
    // use data from the database to response !
    // It sends the result to http://localhost:3000/frontend

    Ok(())
}
// async fn response_to_client(anwser: Request) -> Result<String,Box<dyn std::error::Error>>{
//  //response to request by getting data out of the database(for now just a normal text file)
//  //return the found values
//  let response = Client::new()
//      .post("http://localhost:3000/frontend")
//      .json(&anwser)
//      .send()
//      .await?
//      .error_for_status()?;

//     let text = response.text().await?;
//  Ok(text)
// }
