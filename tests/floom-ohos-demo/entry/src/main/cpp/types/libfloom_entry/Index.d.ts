// libfloom_entry.so binds the XComponent surface in its N-API Init (via
// `libraryname`) and drives frames natively. The text functions are the host
// seam: ArkUI renders the fields, Rust reports which slots it needs.
declare const api: {
  wantsIme(): boolean;
  back(): void;
  textInput(value: string): void;
  nativeTextInit(): string;
  nativeTextSet(
    slot: number,
    start: number,
    end: number,
    insert: string,
    caret: number
  ): boolean;
  nativeTextFocus(slot: number): void;
  nativeTextBlur(slot: number): void;
  nativeTextDestroy(slot: number): void;
};
export default api;
