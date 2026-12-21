import extension from "../../src/index.ts";
import { ExtensionSpy } from "./extension-spy.ts";

const omp = new ExtensionSpy();
extension(omp as never);
await omp.emit("session_start");
