"""Desktop review for Linux and macOS. Git operations stay in the CLI."""
import json
import sys
from pathlib import Path


def merge_view(parent, file):
    from tkinter import Text, ttk
    from tkinter.scrolledtext import ScrolledText

    regions = file["regions"]
    changes = [r for r in regions if r["changed"]]
    values = [r["result"] for r in changes]
    reviewed = [v is not None for v in values]
    at = next((i for i, done in enumerate(reviewed) if not done), 0)
    frame = ttk.Frame(parent)
    bar = ttk.Frame(frame)
    bar.pack(fill="x")
    previous = ttk.Button(bar, text="Previous change", command=lambda: move(-1))
    following = ttk.Button(bar, text="Next change", command=lambda: move(1))
    previous.pack(side="left")
    following.pack(side="left")
    ttk.Button(bar, text="Use both", command=lambda: accept(3)).pack(side="left")
    progress = ttk.Label(bar, padding=6)
    progress.pack(side="left")
    body = ttk.Frame(frame)
    body.pack(fill="both", expand=True)
    body.rowconfigure(0, weight=1)
    boxes = []
    for i, (heading, action, color) in enumerate((
        ("This device", "Use device", "#fbe8e6"),
        ("Merge result", "Accept result", "white"),
        ("Upstream", "Use upstream", "#def3e7"),
    )):
        body.columnconfigure(i, weight=1, uniform="pane")
        col = ttk.LabelFrame(body, text=heading)
        col.grid(row=0, column=i, sticky="nsew", padx=2)
        ttk.Button(col, text=action, command=lambda side=i: accept(side)).pack(fill="x")
        box = ScrolledText(col, width=1, height=6, wrap="word", undo=i == 1,
                           background="white", foreground="#162020", font="TkFixedFont")
        box.pack(fill="both", expand=True)
        box.tag_configure("change", background=color)
        boxes.append(box)
    base = Text(frame, height=3, width=1, font="TkFixedFont")
    ttk.Button(frame, text="Common ancestor of this change",
               command=lambda: base.pack_forget() if base.winfo_manager() else base.pack(fill="x")).pack(anchor="w")

    def fill(box, text, editable=False):
        box.configure(state="normal")
        box.delete("1.0", "end")
        box.insert("1.0", text.replace("\r\n", "\n"))
        box.edit_reset()
        box.edit_modified(False)
        if not editable:
            box.configure(state="disabled")

    def update_progress():
        status = "Reviewed" if reviewed[at] else "Needs review"
        progress.configure(text=f"Change {at + 1} of {len(changes)}     {status}     {reviewed.count(False)} remaining")

    def remember():
        if boxes[1].edit_modified():
            value = boxes[1].get("1.0", "end-1c")
            r = changes[at]
            values[at] = value.replace("\n", "\r\n") if "\r\n" in r["local"] + r["base"] else value
            boxes[1].edit_modified(False)
            reviewed[at] = False
            update_progress()

    def refresh():
        r = changes[at]
        for box, side in ((boxes[0], "left"), (boxes[2], "right")):
            box.configure(state="normal")
            box.delete("1.0", "end")
            for span in r[side]:
                box.insert("end", span["text"], ("change",) if span["highlight"] else ())
            box.configure(state="disabled")
        fill(boxes[1], r["base"] if values[at] is None else values[at], True)
        fill(base, r["base"])
        previous.configure(state="normal" if at else "disabled")
        following.configure(state="normal" if at + 1 < len(changes) else "disabled")
        update_progress()

    def move(step):
        nonlocal at
        remember()
        at += step
        refresh()

    def accept(side):
        remember()
        r = changes[at]
        if side == 3:
            separator = ""
            if r["local"] and r["upstream"] and not r["local"].endswith("\n"):
                separator = "\r\n" if "\r\n" in r["local"] + r["base"] else "\n"
            values[at] = r["local"] + separator + r["upstream"]
        elif side != 1:
            values[at] = r["local" if side == 0 else "upstream"]
        elif values[at] is None:
            values[at] = r["base"]
        reviewed[at] = True
        refresh()

    def read():
        nonlocal at
        remember()
        if False in reviewed:
            at = reviewed.index(False)
            refresh()
            raise ValueError(f"Review change {at + 1} in {file['path']} before publishing.")
        results = iter(values)
        return "".join(next(results) if r["changed"]
                       else r["base"] for r in regions)

    boxes[1].bind("<<Modified>>", lambda _: remember())
    refresh()
    return frame, read


def build(root, review, approve):
    from tkinter import messagebox, ttk
    from tkinter.scrolledtext import ScrolledText

    root.title("Review shared context - peerctx")
    root.geometry(f"{min(1080, root.winfo_screenwidth())}x{min(740, root.winfo_screenheight())}")
    root.minsize(480, 360)
    frame = ttk.Frame(root, padding=8)
    frame.pack(fill="both", expand=True)
    ttk.Label(frame, text="Publishing to " + review["target"]).pack(anchor="w")
    tabs = ttk.Notebook(frame)
    tabs.pack(fill="both", expand=True)
    selections = []

    def readonly(parent, text):
        box = ScrolledText(parent, wrap="word", width=1, height=3)
        box.insert("1.0", text)
        box.configure(state="disabled")
        box.pack(fill="both", expand=True)

    overview = ttk.Frame(tabs)
    tabs.add(overview, text="Changes to publish")
    readonly(overview, "Outgoing local commits:\n" + review["outgoing"]
             + "\n\nChanges relative to upstream (before choices):\n" + review["diff"])

    def add_file(file):
        panel = ttk.Frame(tabs)
        tabs.add(panel, text=file["path"])
        mode_bar = ttk.Frame(panel)
        mode_bar.pack(fill="x")
        classic = ttk.Frame(panel)
        compare = ttk.Frame(classic)
        compare.pack(fill="both", expand=True)
        compare.columnconfigure(0, weight=1)
        compare.rowconfigure(0, weight=1)
        versions = ttk.Frame(compare)
        versions.grid(row=0, column=0, sticky="nsew")
        for n, (key, title) in enumerate((("base", "Common base"), ("local", "This device"), ("remote", "Upstream"))):
            group = ttk.LabelFrame(versions, text=title)
            group.grid(row=0, column=n, sticky="nsew", padx=2)
            versions.columnconfigure(n, weight=1, uniform="version")
            readonly(group, file[key] if file[key] is not None else "(file absent)")
        versions.rowconfigure(0, weight=1)
        options = {"Keep this device": file["local"], "Keep upstream": file["remote"]}
        if file["combined"] is not None:
            options["Combine appended rules"] = file["combined"]
        merge, read_merge = merge_view(panel, file)
        select = ttk.Combobox(mode_bar, state="readonly", values=["Three-way merge", *options, "Select lines", "Edit result"])
        select.pack(fill="x", pady=4)
        ttk.Label(classic, text="Result to save").pack(anchor="w")
        result = ScrolledText(classic, wrap="word", height=5, state="disabled", undo=True)
        result.pack(fill="both", expand=True)
        selected = None

        line_panel = ttk.Frame(compare)
        line_panel.grid(row=0, column=0, sticky="nsew")
        line_panel.columnconfigure(0, weight=1)
        line_panel.rowconfigure(0, weight=1)
        columns = ("keep", "local", "upstream", "text")
        grid = ttk.Treeview(line_panel, columns=columns, show="headings", selectmode="browse", height=5)
        for key, title, width in zip(columns, ("Include", "Device #", "Upstream #", "Text"), (65, 75, 85, 550)):
            grid.heading(key, text=title)
            grid.column(key, width=width, stretch=(key == "text"))
        vertical = ttk.Scrollbar(line_panel, orient="vertical", command=grid.yview)
        horizontal = ttk.Scrollbar(line_panel, orient="horizontal", command=grid.xview)
        grid.configure(yscrollcommand=vertical.set, xscrollcommand=horizontal.set)
        grid.grid(row=0, column=0, sticky="nsew")
        vertical.grid(row=0, column=1, sticky="ns")
        horizontal.grid(row=1, column=0, sticky="ew")
        grid.tag_configure("local", background="#fbe8e6", foreground="#562521")
        grid.tag_configure("upstream", background="#def3e7", foreground="#17432c")
        included = [line["local"] is not None for line in file["lines"]]

        def selected_text():
            parts = []
            for keep, line in zip(included, file["lines"]):
                if keep:
                    if parts and not parts[-1].endswith("\n"):
                        parts.append("\r\n" if "\r\n" in file["local"] else "\n")
                    parts.append(line["text"])
            return "".join(parts)

        def refresh_row(i):
            line = file["lines"][i]
            shared = line["local"] is not None and line["upstream"] is not None
            tag = "shared" if shared else ("local" if line["local"] is not None else "upstream")
            text = line["text"].rstrip("\r\n")
            if not line["text"].endswith("\n"):
                text += "  [no final newline]"
            values = ("Shared" if shared else ("Yes" if included[i] else "No"),
                      line["local"] or "", line["upstream"] or "", text)
            if grid.exists(str(i)):
                grid.item(str(i), values=values, tags=(tag,))
            else:
                grid.insert("", "end", iid=str(i), values=values, tags=(tag,))

        def toggle(row):
            if row:
                i = int(row)
                line = file["lines"][i]
                if line["local"] is None or line["upstream"] is None:
                    included[i] = not included[i]
                    refresh_row(i)
                    choose()

        grid.bind("<ButtonRelease-1>", lambda e: toggle(grid.identify_row(e.y)) if grid.identify_region(e.x,e.y) == "cell" else None)
        grid.bind("<space>", lambda _e: toggle(grid.focus()))
        versions.tkraise()

        def choose(_event=None):
            nonlocal selected
            choice = select.get()
            if choice == "Three-way merge":
                classic.pack_forget()
                merge.pack(fill="both", expand=True)
                selected = choice
                return
            merge.pack_forget()
            classic.pack(fill="both", expand=True)
            result.configure(state="normal")
            if choice == "Select lines":
                if not grid.get_children():
                    for i in range(len(included)):
                        refresh_row(i)
                line_panel.tkraise()
            else:
                versions.tkraise()
            if choice == "Select lines" or choice in options or selected is None:
                result.delete("1.0", "end")
                value = selected_text() if choice == "Select lines" else options.get(choice, file["local"])
                result.insert("1.0", value.replace("\r\n", "\n"))
            if choice != "Edit result":
                result.configure(state="disabled")
            selected = choice

        def read():
            if selected == "Three-way merge":
                try:
                    return read_merge()
                except ValueError:
                    tabs.select(panel)
                    raise
            if selected is None:
                tabs.select(panel)
                raise ValueError("Choose a resolution for " + file["path"])
            if selected == "Select lines":
                return selected_text()
            if selected in options:
                return options[selected]
            text = result.get("1.0", "end-1c")
            return text.replace("\n", "\r\n") if "\r\n" in file["local"] else text

        select.bind("<<ComboboxSelected>>", choose)
        select.set("Combine appended rules" if file["combined"] is not None else "Three-way merge")
        choose()
        return read

    for file in review["files"]:
        selections.append(add_file(file))
    if selections:
        tabs.select(1)

    def publish():
        try:
            values = [read() for read in selections]
            approve(values)
        except (ValueError, OSError) as exc:
            messagebox.showerror("peerctx", str(exc), parent=root)
            return
        root.destroy()

    buttons = ttk.Frame(frame)
    buttons.pack(fill="x", pady=(6, 0))
    ttk.Button(buttons, text="Save and publish", command=publish).pack(side="right")
    ttk.Button(buttons, text="Close", command=root.destroy).pack(side="right", padx=4)


def main():
    try:
        import tkinter as tk
    except ImportError:
        return 78
    try:
        root = tk.Tk()
    except tk.TclError:
        return 78
    data = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
    approved = Path(sys.argv[2])
    build(root, data, lambda values: approved.write_text(json.dumps(values), encoding="utf-8"))
    root.mainloop()
    return 0


if __name__ == "__main__":
    sys.exit(main())
