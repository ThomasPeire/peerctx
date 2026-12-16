"""Drive the Tk controls using disposable in-memory merge previews."""
import pathlib
import runpy
import tkinter as tk
from tkinter import ttk

editor = pathlib.Path(__file__).resolve().parents[2] / "crates/peerctx/src/conflict/editor.py"
build = runpy.run_path(str(editor))["build"]


def descendants(widget):
    for child in widget.winfo_children():
        yield child
        yield from descendants(child)


def exercise(close):
    root = tk.Tk()
    payload = {"target": "origin/main", "outgoing": "Local commit", "diff": "Change",
               "files": [{"path": "rule.md", "base": "Old", "local": "Local\r\n",
                          "remote": "Upstream\n", "combined": None},
                         {"path": "extra.md", "base": "", "local": "- A\n", "remote": "- B\n",
                          "combined": "- A\n- B\n"}]}
    approved = []
    build(root, payload, approved.append)
    root.update()
    widgets = list(descendants(root))
    buttons = {w.cget("text"): w for w in widgets if isinstance(w, ttk.Button)}
    if close:
        buttons["Close"].invoke()
        assert approved == []
    else:
        choice = next(w for w in widgets if isinstance(w, ttk.Combobox))
        choice.set("Keep upstream")
        choice.event_generate("<<ComboboxSelected>>")
        root.update()
        choice.set("Edit result")
        choice.event_generate("<<ComboboxSelected>>")
        root.update()
        text = next(w for w in widgets if isinstance(w, tk.Text) and w.cget("state") == "normal")
        assert text.get("1.0", "end-1c") == "Upstream\n"
        text.insert("end-1c", "Reviewed\n")
        buttons["Save and publish"].invoke()
        assert approved == [["Upstream\r\nReviewed\r\n", "- A\n- B\n"]], approved


exercise(True)
exercise(False)
