import extension from "../../src/index.ts";
import { ExtensionSpy } from "./extension-spy.ts";

const omp = new ExtensionSpy();
extension(omp as never);
omp.emit("session_start");
