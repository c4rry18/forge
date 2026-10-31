export function ADDTOLOG(msg: string,isError:boolean,le: HTMLElement) {
    if (le !== null){
        console.log("da ist der Fehler")
    }

    if (isError) {
        le.textContent += "Error" + msg +'\n';
    }else {
        le.textContent += msg;
    }
}