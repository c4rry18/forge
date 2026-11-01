import { DataError } from "../errors";

const overlay = document.getElementById("get-data-overlay");
const name_input = document.getElementById("name-input") as HTMLInputElement;
const date_input = document.getElementById("date-input") as HTMLInputElement;
const input_input = document.getElementById("input-input") as HTMLInputElement;
const CMDI = document.getElementById('SelectCommand') as HTMLSelectElement;
const confirm_btn = document.getElementById("confirm-input-btn");

function wait(ms: number): Promise<void>{
    return new Promise(resolve => setTimeout(resolve,ms));
}
export async function waitUntil(USI: UserInput,condition?: () => boolean,con?: (a:[UserInput]) => boolean): Promise<void> {

    if (condition !== undefined){
        while (!condition()) {
            await wait(100);
        }
    }else if (con !== undefined){
        while (!con([USI])){
            await wait(100);
        }
    }
}
import { log_output } from "../main";
export async function get_values_for_request(): Promise<UserInput> {
  try{

    if (overlay != null){
      overlay.hidden = false;
    }
    const [fir,sec,thi,tho] = [name_input?.value ?? "",date_input.value ?? "",input_input.value ?? "",Number(CMDI.value) ?? CommandForBackend.none];
    await waitUntil({name:fir,date:sec,input: thi,backendCmd:tho},undefined,() => name_input.value !== "" && date_input.value !== "" && input_input.value !== "" && Number(CMDI.value) !== 4)
    return {name:fir,date:sec,input:thi,backendCmd:tho};
  }catch {
    throw new DataError("",log_output);
  }
}
export interface UserInput {
  name: string;
  date: string;
  input: string;
  backendCmd: CommandForBackend;
}
enum CommandForBackend {
  Add,
  Remove,
  Return,
  ListRightsOfUser,
  none,
}