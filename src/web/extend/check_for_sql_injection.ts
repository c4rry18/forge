import { InjektionCheckError } from "../errors";
export class check_for_sql_injection{
    public check(input: string,log: HTMLInputElement) {
        if (input === "' OR '1'='1" || input === "' or '1'='1"){
            this.if_found(log);
        }
    }
    private if_found(l: HTMLInputElement): void{ 
        try{
            l.placeholder = 'nice try...';
        }catch(error){
            throw new InjektionCheckError("couldn't check for sqlinjektions.Stopping the connection to Database for this try.For your Safety :)");
        }
    }
}
