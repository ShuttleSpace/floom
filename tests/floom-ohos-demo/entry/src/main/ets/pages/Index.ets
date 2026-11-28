import nativeApi from 'libfloom_entry.so';

interface FloomTextSelection {
  anchor: number;
  focus: number;
}

interface FloomTextCommand {
  kind: string;
  slot: number;
  generation: number;
  x: number;
  y: number;
  width: number;
  height: number;
  value: string;
  selection: FloomTextSelection;
  placeholder: string;
  multiline: boolean;
  enabled: boolean;
  visible: boolean;
  start?: number;
  end?: number;
  insert?: string;
  caret?: number;
}

@Observed
class FloomTextItem {
  slot: number = 0;
  generation: number = 0;
  x: number = 0;
  y: number = 0;
  width: number = 0;
  height: number = 0;
  value: string = '';
  selectionAnchor: number = 0;
  selectionFocus: number = 0;
  placeholder: string = '';
  multiline: boolean = false;
  enabled: boolean = true;
  visible: boolean = true;

  apply(command: FloomTextCommand): void {
    this.slot = command.slot;
    this.generation = command.generation;
    this.x = command.x;
    this.y = command.y;
    this.width = command.width;
    this.height = command.height;
    this.value = command.value;
    this.selectionAnchor = command.selection.anchor;
    this.selectionFocus = command.selection.focus;
    this.placeholder = command.placeholder;
    this.multiline = command.multiline;
    this.enabled = command.enabled;
    this.visible = command.visible;
  }
}

// ArkUI counts UTF-16 code units; the Rust edit ABI counts UTF-8 bytes. Stop
// at a code-point boundary so a sliced surrogate never reaches Rust.
function codePointOffset(text: string, offset: number): number {
  let units = 0;
  for (const character of text) {
    const next = units + character.length;
    if (next >= offset) {
      return units;
    }
    units = next;
  }
  return units;
}

function utf8Length(text: string): number {
  let bytes = 0;
  for (const character of text) {
    const point = character.codePointAt(0) ?? 0;
    bytes += point <= 0x7F ? 1 : point <= 0x7FF ? 2 : point <= 0xFFFF ? 3 : 4;
  }
  return bytes;
}

@Entry
@Component
struct Index {
  @State items: FloomTextItem[] = [];

  aboutToAppear(): void {
    // The provider lives in Rust's frame loop; there is no callback into the
    // UI thread, so the host drains its command queue on a short timer.
    setInterval(() => {
      this.syncTextViews();
    }, 16);
  }

  syncTextViews(): void {
    const raw: string = nativeApi.nativeTextInit();
    const commands: FloomTextCommand[] = JSON.parse(raw) as FloomTextCommand[];
    for (const command of commands) {
      if (command.kind === 'destroy') {
        this.items = this.items.filter((item: FloomTextItem) => item.slot !== command.slot);
        continue;
      }
      if (command.kind === 'focus') {
        focusControl.requestFocus(`floom-text-${command.slot}`);
        continue;
      }
      if (command.kind === 'blur') {
        continue;
      }
      const existing: number = this.items.findIndex(
        (item: FloomTextItem) => item.slot === command.slot
      );
      if (existing >= 0) {
        this.items[existing].apply(command);
        this.items = [...this.items];
      } else {
        const item = new FloomTextItem();
        item.apply(command);
        this.items = [...this.items, item];
      }
    }
  }

  reportEdit(item: FloomTextItem, value: string, options?: TextChangeOptions): void {
    const old: string = options?.oldContent ?? item.value;
    const before: TextRange | undefined = options?.rangeBefore;
    const after: TextRange | undefined = options?.rangeAfter;
    const startUtf16: number =
      before === undefined ? 0 : codePointOffset(old, before.start ?? 0);
    const endUtf16: number =
      before === undefined ? old.length : codePointOffset(old, before.end ?? old.length);
    const insert: string =
      after === undefined ? value : value.substring(after.start ?? 0, after.end ?? value.length);
    const start: number = utf8Length(old.substring(0, startUtf16));
    const end: number = utf8Length(old.substring(0, endUtf16));
    const caret: number = start + utf8Length(insert);
    nativeApi.nativeTextSet(item.slot, start, end, insert, caret);
    item.value = value;
  }

  build() {
    Stack() {
      XComponent({ id: 'floom', type: XComponentType.SURFACE, libraryname: 'floom_entry' })
        .width('100%')
        .height('100%')

      ForEach(this.items, (item: FloomTextItem) => {
        if (item.multiline) {
          TextArea({ text: item.value, placeholder: item.placeholder })
            .id(`floom-text-${item.slot}`)
            .position({ x: item.x, y: item.y })
            .width(item.width)
            .height(item.height)
            .fontSize(16)
            .fontColor('#1D1B20')
            .backgroundColor(Color.White)
            .border({ width: 1, color: '#1D1B20' })
            .borderRadius(4)
            .padding({ left: 12, right: 12 })
            .enabled(item.enabled)
            .visibility(item.visible ? Visibility.Visible : Visibility.None)
            .onChange((value: string, _preview: PreviewText | undefined, options?: TextChangeOptions) => {
              this.reportEdit(item, value, options);
            })
            .onFocus(() => {
              nativeApi.nativeTextFocus(item.slot);
            })
            .onBlur(() => {
              nativeApi.nativeTextBlur(item.slot);
            })
            .aboutToDisappear(() => {
              nativeApi.nativeTextDestroy(item.slot);
            })
        } else {
          TextInput({ text: item.value, placeholder: item.placeholder })
            .id(`floom-text-${item.slot}`)
            .position({ x: item.x, y: item.y })
            .width(item.width)
            .height(item.height)
            .fontSize(16)
            .fontColor('#1D1B20')
            .backgroundColor(Color.White)
            .border({ width: 1, color: '#1D1B20' })
            .borderRadius(4)
            .padding({ left: 12, right: 12 })
            .enabled(item.enabled)
            .visibility(item.visible ? Visibility.Visible : Visibility.None)
            .onChange((value: string, _preview: PreviewText | undefined, options?: TextChangeOptions) => {
              this.reportEdit(item, value, options);
            })
            .onFocus(() => {
              nativeApi.nativeTextFocus(item.slot);
            })
            .onBlur(() => {
              nativeApi.nativeTextBlur(item.slot);
            })
            .aboutToDisappear(() => {
              nativeApi.nativeTextDestroy(item.slot);
            })
        }
      }, (item: FloomTextItem) => `${item.slot}-${item.generation}`)
    }
    .width('100%')
    .height('100%')
  }
}
