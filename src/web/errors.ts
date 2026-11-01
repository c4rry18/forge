export class SendError extends Error {
    constructor(message: string,le: HTMLElement | null | undefined) {
        super(message);
        this.name = "SendError";
        Object.setPrototypeOf(this, SendError.prototype);
        this.ADDTOLOG(message, le);
    }

    private ADDTOLOG(msg: string,le: HTMLElement | null | undefined) {
        if (le) {
            le.textContent += "SendError!:" + msg + '\n';
        }else{
            console.error("error while priting to Log!");
        }
    }
}
export class DataError extends Error {
    constructor(message: string,le: HTMLElement | null | undefined) {
        super(message);
        this.name = "DataError";
        Object.setPrototypeOf(this,DataError.prototype);
        this.ADDTOLOG(message,le);
    }
    private ADDTOLOG(msg: string,le: HTMLElement | null | undefined) {
        if (le) {
            le.textContent += "DataError!:" + msg + '\n';
        }else {
            console.error("error while priting to Log!");
        }
    }
}
export class InjektionCheckError extends Error{
    constructor(message: string,){
        super(message);
        this.name = "InjektionCheckError";
        Object.setPrototypeOf(this,InjektionCheckError.prototype);
        console.error(message);
    }
}