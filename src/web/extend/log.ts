export function ADDTOLOG(msg: string,isError:boolean,le: HTMLElement | null) {
    if (le === null){
       return;
    }

    if (isError) {
        le.textContent += "Error" + msg +'\n';
    }else {
        le.textContent += msg;
    }
}