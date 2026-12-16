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


def exercise(mode):
    root = tk.Tk()
    payload = {"target": "origin/main", "outgoing": "Local commit", "diff": "Change",
               "files": [{"path": "rule.md", "base": "Old", "local": "Local\r\n",
                          "remote": "Upstream\n", "combined": None},
                         {"path": "extra.md", "base": "", "local": "- A\n", "remote": "- B\n",
                          "combined": "- A\n- B\n"}]}
    for file in payload["files"]:
        file["lines"] = [{"local": 1, "upstream": None, "text": file["local"]},
                         {"local": None, "upstream": 1, "text": file["remote"]}]
    approved = []
    build(root, payload, approved.append)
    root.update()
    widgets = list(descendants(root))
    buttons = {w.cget("text"): w for w in widgets if isinstance(w, ttk.Button)}
    if mode == "close":
        buttons["Close"].invoke()
        assert approved == []
    elif mode == "lines":
        choice = next(w for w in widgets if isinstance(w, ttk.Combobox))
        choice.set("Select lines")
        choice.event_generate("<<ComboboxSelected>>")
        root.update()
        grid = next(w for w in widgets if isinstance(w, ttk.Treeview))
        assert grid.set("0", "local") == "1"
        assert grid.set("1", "upstream") == "1"
        assert grid.item("1", "tags") == ("upstream",)
        x, y, width, height = grid.bbox("1", "keep")
        grid.event_generate("<ButtonRelease-1>", x=x+width//2, y=y+height//2)
        root.update()
        assert grid.set("1", "keep") == "Yes"
        buttons["Save and publish"].invoke()
        assert approved == [["Local\r\nUpstream\n", "- A\n- B\n"]], approved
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


exercise("close")
exercise("edit")
exercise("lines")
