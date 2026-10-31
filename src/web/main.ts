import {SendError,DataError} from "./errors"
import {ADDTOLOG} from "./extend/log";

const log_output = document.getElementById("request-log") as HTMLElement | null;
const request_button: HTMLElement = document.getElementById("send_request-btn");

request_button?.addEventListener('click', async () => {
  try {
    const datafromuser = await get_values_for_request();
    await send_request_and_get_response(datafromuser);
  } catch(err) {

    const aktuellesLog = document.getElementById("request-log");

    const fehlermeldung = err instanceof Error ? err.message : String(err);

    new DataError(fehlermeldung, aktuellesLog);
  }
});
enum CommandForBackend {
  Add,
  Remove,
  Return,
  ListRightsOfUser,
  none,
}

async function send_request_and_get_response(input: UserInput): Promise<void> {
  try {
    const response = await fetch('http://127.0.0.1:3000/backend', {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json'
      },
      body: JSON.stringify({input})
    });
    if (!response.ok) {
      throw new SendError("Failed to send request!");
    }
    //recieve a response from backend and display it on the log!
  } catch (error) {
    ADDTOLOG("" + error,true);
  }
}
export interface UserInput {
  name: string;
  date: string;
  input: string;
  backendCmd: CommandForBackend;
}
const overlay = document.getElementById("get-data-overlay");
const name_input = document.getElementById("name-input");
const date_input = document.getElementById("date-input");
const input_input = document.getElementById("input-input");
//add the field for the Command for the backend
const confirm_btn = document.getElementById("confirm-input-btn");
async function get_values_for_request(): Promise<UserInput> {
  if (overlay != null){
    overlay.hidden = false;
  }
  while (true) {
    const [fir,sec,thi,tho] = [name_input?.value || "",date_input.value || "",input_input.value || ""];
    //stay here until every field is not empty
    if (fir === "" || sec === "" || thi === "" || tho === "") {

    }else{
      continue;
    }
  }
  return {fir,sec,thi,tho};
}