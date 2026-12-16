"""Desktop review for Linux and macOS. Git operations stay in the CLI."""
import json
import sys
from pathlib import Path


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
        versions = ttk.Frame(panel)
        versions.pack(fill="both", expand=True)
        for n, (key, title) in enumerate((("base", "Common base"), ("local", "This device"), ("remote", "Upstream"))):
            group = ttk.LabelFrame(versions, text=title)
            group.grid(row=0, column=n, sticky="nsew", padx=2)
            versions.columnconfigure(n, weight=1, uniform="version")
            readonly(group, file[key] if file[key] is not None else "(file absent)")
        versions.rowconfigure(0, weight=1)
        options = {"Keep this device": file["local"], "Keep upstream": file["remote"]}
        if file["combined"] is not None:
            options["Combine appended rules"] = file["combined"]
        select = ttk.Combobox(panel, state="readonly", values=[*options, "Edit result"])
        select.pack(fill="x", pady=4)
        ttk.Label(panel, text="Result to save").pack(anchor="w")
        result = ScrolledText(panel, wrap="word", height=5, state="disabled", undo=True)
        result.pack(fill="both", expand=True)
        selected = None

        def choose(_event=None):
            nonlocal selected
            choice = select.get()
            result.configure(state="normal")
            if choice in options or selected is None:
                result.delete("1.0", "end")
                result.insert("1.0", options.get(choice, file["local"]).replace("\r\n", "\n"))
            if choice != "Edit result":
                result.configure(state="disabled")
            selected = choice

        def read():
            if selected is None:
                tabs.select(panel)
                raise ValueError("Choose a resolution for " + file["path"])
            if selected in options:
                return options[selected]
            text = result.get("1.0", "end-1c")
            return text.replace("\n", "\r\n") if "\r\n" in file["local"] else text

        select.bind("<<ComboboxSelected>>", choose)
        if file["combined"] is not None:
            select.set("Combine appended rules")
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
