export interface FileAppender {
  append(path: string, text: string): void;
}
