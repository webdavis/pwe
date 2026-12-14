import type { FileAppender } from "../../src/file-appender.ts";

export class FileAppenderSpy implements FileAppender {
  appended: { path: string; text: string }[] = [];

  append(path: string, text: string): void {
    this.appended.push({ path, text });
  }

  lines(path: string): Record<string, unknown>[] {
    return this.appended.filter((a) => a.path === path).map((a) => JSON.parse(a.text));
  }
}
