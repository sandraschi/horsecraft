# HorseCraft

## Get Started

Double-click `start.bat`. The window opens on Mira, a 520 kg Lipizzan. On the demo rule that is 8840 g of hay a day. Pick another breed in the left sidebar, or drag the weight and the hay figure follows.

### First steps

1. **Open the stable.** Double-click `start.bat` (or run `.\start.ps1`). Mira, a 520 kg
   Lipizzan, is shown with 8840 g of hay a day.
2. **Pick a breed.** Choose another of the eight breeds in the left sidebar; the breed note
   changes.
3. **Set the weight.** Drag the weight; the hay figure follows (17 g per kg of body weight).
4. **Write in the diary.** Type a line in the diary box and use Insert > Diary line; it is kept
   with today's date.
5. **Save and reopen.** File > Save writes the last result to
   `%LOCALAPPDATA%\craft-boards\horsecraft.json`; File > Open reads it back.

## Functions

Eight breeds (Lipizzan, Haflinger, Noriker, Shagya, Friesian, Icelandic, Quarter Horse, Exmoor). Hay is 17 g per kg of body weight, for weights from 1 to 1500 kg. The diary keeps dated lines. Reminders: farrier every 42 days, dentist every 365 days. Deworming is a fecal test, not a calendar. File > Save writes the last command result to `%LOCALAPPDATA%\craft-boards\horsecraft.json`. File > Open reads it back.

## Usage

View switches Dark, Light, English, and Deutsch, and zooms the type. Insert > Diary line adds the text in the diary box. Modify > Apply weight and Commands > Hay both run the hay figure through the command bus. Window > Chat opens the dock (Ctrl+J). Type a model name for a local Ollama endpoint at `127.0.0.1:11434`. An empty model box returns `no model selected` and does not invent an answer. Help > Command Palette (Ctrl+K) runs the same actions as the menus.

### On the command line

Every command prints JSON on stdout:

```text
horsecraft-mcp demo
horsecraft-mcp breeds
horsecraft-mcp breed <id>
horsecraft-mcp hay 520
```

`breeds` lists the ids `breed` takes; `hay 520` gives the 8840 g of the demo horse.

### For agents (MCP)

`horsecraft-mcp mcp` speaks MCP on stdin and stdout (logs go to stderr). Tools: `horse_demo`,
`horse_breeds`, `horse_breed`, `horse_hay`.

## Tips

The hay number is a maintenance demo, not a feeding plan. Do not schedule wormer from the calendar. The portrait is Mira's grey Lipizzan; the breed note still applies if you switch horses.

- Ctrl+K opens the Command Palette: every menu action, searchable.
- Ctrl+J opens the chat dock; type the name of a model your local Ollama has.
- Weigh with a weight tape and enter that figure; a guessed weight makes the hay figure wrong.
- `horsecraft-mcp hay <kg>` answers the hay question without opening the window.
- `horsecraft-mcp breeds` lists the breed ids; `breed <id>` shows one breed's note.

## Other Crafts

BridgeClubCraft deals a hand and scores an undoubled contract. PhilosopherCraft checks a sentence for a few familiar phrases. CrochetCraft turns a gauge swatch into a scarf count.

- These are sibling demo crafts from the same batch; no data passes between them.

## Common Pitfalls & Safety

- **Not a feeding plan, not a diagnosis.** 17 g of hay per kg is a maintenance demo figure.
  Work, age, pregnancy, illness and the hay itself change what a horse needs; ask your vet or a
  feeding advisor.
- **Deworming follows a fecal test**, not the calendar. HorseCraft gives no wormer dates on
  purpose.
- **Fixed reminder intervals.** Farrier every 42 days and dentist every 365 days are demo
  defaults; your horse may need other intervals.
- **What Save keeps.** File > Save writes the last result only; File > Open reads that one back.
- **Chat runs on your local Ollama** (`127.0.0.1:11434`); with no model chosen it answers
  `no model selected` rather than inventing advice.

## Planned Extensions

No roadmap in this repo (as of 2026-12-13). HorseCraft is the 0.1 demo from
`mcp-central-docs/projects/craft-fleet/NEW_CRAFT_APPS.md`.
