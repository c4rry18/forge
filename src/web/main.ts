import {SendError,DataError} from "./errors"
import {ADDTOLOG} from "./extend/log";
import {UserInput,get_values_for_request } from "./extend/get_user_vals";

const log_output = document.getElementById("request-log") as HTMLInputElement | null;
const request_button: HTMLElement = document.getElementById("send_request-btn") as HTMLElement;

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
      throw new SendError("Failed to send request!",log_output);
    }
    //recieve a response from backend and display it on the log!
  } catch (error) {
    ADDTOLOG("" + error,true,log_output);
  }
}