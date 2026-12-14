import { appendFileSync, mkdirSync } from "node:fs";
import { dirname } from "node:path";
import type { FileAppender } from "./file-appender.ts";

export class NodeFileAppender implements FileAppender {
  append(path: string, text: string): void {
    mkdirSync(dirname(path), { recursive: true });
    appendFileSync(path, text);
  }
}
