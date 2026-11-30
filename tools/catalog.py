"""Rebuild the CMS compatibility catalogue using a local 4.13 distribution."""
import argparse
from html.parser import HTMLParser
from pathlib import Path
import re
import subprocess
import tempfile


class PlainText(HTMLParser):
    def __init__(self):
        super().__init__()
        self.parts = []

    def handle_data(self, data):
        self.parts.append(data)

    def handle_starttag(self, tag, attrs):
        if tag in {"br", "p", "li", "tr"}:
            self.parts.append("\n")


grammar = set("IF ELSE END_IF WHILE FOR END_CYC BREAK SWITCH CASE DEFAULT END_SWITCH SUB END_SUB THREAD END_THREAD SETTHREAD GOTO AND OR XOR GOSUB IF_KEYDOWN".split())
families = {
    "constr": "Управление исполнением", "var": "Данные и вычисления", "str": "Строки, обмен и файлы",
    "script": "Сценарий и система", "winapi": "Окна Windows", "mouse": "Мышь", "keyboard": "Клавиатура",
    "screen": "Экран", "output": "Вывод", "other": "Другие свидетельства",
}
aliases = {"COLORRGB": ["COLORR","COLORG","COLORB"], "SENDPOST": ["SENDMESSAGE","POSTMESSAGE"],
           "RCLICK": ["RCLICK","RDOWN","RUP"], "MCLICK": ["MCLICK","MDOWN","MUP"],
           "LOGWRITE": ["PRINT","LOGWRITE"]}
manual = {
    "SETTHREAD":"SETTHREAD(name, state)", "PRINT":"PRINT(value, …)", "STR":"STR(value)", "NUM":"NUM(value)",
    "CASE":"CASE(value)", "GOSUB":"GOSUB(name)", "WNDACTIVATE":"WNDACTIVATE(hwnd)", "MSGBOX":"MSGBOX(text)",
    **{n:f"{n}(x, y)" for n in "RCLICK RDOWN RUP MCLICK MDOWN MUP".split()},
    **{n:f"{n}(color)" for n in "COLORR COLORG COLORB".split()},
    **{n:f"{n}(hwnd, message, wParam, lParam)" for n in ["SENDMESSAGE","POSTMESSAGE"]},
}
partial = set("SUB THREAD SETTHREAD LOGSHOW GETKBLAYOUT SETKBLAYOUT HGETTEXT HSETTEXT KEYSTRING GETSCREEN WNDBUMP COLORMODE PXLCRC HINTPOPUP GETMESSAGE POSTMESSAGE SENDMESSAGE".split())


def catalog(distribution, executable):
    highlights = set(re.findall(r"(?m)^([A-Z_]+)\s*$", (distribution/"data/keywords.txt").read_text("utf-8-sig")))
    builtin = set(subprocess.check_output([executable, "--commands"], encoding="utf-8-sig").splitlines())
    refs, signatures, groups = {}, dict(manual), {}
    def add(name, group, ref):
        refs.setdefault(name, []).append(ref)
        groups.setdefault(name, group)

    with tempfile.TemporaryDirectory() as folder:
        subprocess.run(["7z", "x", "-y", f"-o{folder}", str(distribution/"help.chm"), "all_*.htm"],
                       check=True, stdout=subprocess.DEVNULL)
        for page in sorted(Path(folder).glob("all_*.htm")):
            group = page.stem[4:]
            if group == "basic":
                continue
            html = re.sub(r"<!--.*?-->", "", page.read_bytes().decode("cp1251"), flags=re.S)
            sections = re.split(r'<a\s+name="([^"]+)"></a>', html, flags=re.I)
            for anchor, body in zip(sections[1::2], sections[2::2]):
                parser = PlainText()
                parser.feed(body)
                text = "".join(parser.parts)
                for name in aliases.get(anchor.upper(), [anchor.upper()]):
                    ref = f"{page.name}#{anchor}"
                    if ref not in refs.get(name, []):
                        add(name, group, ref)
                    sig = re.search(rf"\b{name}\s*\(([^()\n]{{0,140}})\)", text.partition("Синтаксис")[2], re.I)
                    if sig and name not in signatures:
                        signatures[name] = name + "(" + sig[1].strip() + ")"
    for name in grammar - refs.keys():
        add(name, "constr", "all_basic.htm" if name in {"AND","OR","XOR"} else
            "пример test_big" if name == "GOSUB" else
            "help/history.html" if name in {"BREAK","IF_KEYDOWN"} else "all_constr.htm")
    for name in ("NUM", "STR"):
        add(name, "var", "all_basic.htm, примеры преобразований")
    for name in ("MSGBOX", "WNDACTIVATE"):
        add(name, "other", "локальный сценарий, расширение CmsDesk")
    for name in sorted(highlights):
        add(name, groups.get(name, "other"), "keywords.txt")
    for name in sorted(builtin - refs.keys()):
        add(name, "other", "реестр CmsDesk")

    lines = ["# Команды и конструкции", "",
             f"В таблице {len(refs)} разных имён из открытых разделов локальной CHM, словаря подсветки и дополнительных свидетельств. "
             f"Словарь подсветки содержит {len(highlights)} записи. Директивы, служебные переменные и группы констант перечислены в [обзоре](inventory.md).", "",
             "Разделы с расширением .htm находятся внутри help.chm. Имена из словаря подсветки сами по себе не подтверждают исполнимость. "
             "Статус «Есть» означает наличие обработчика в CmsDesk. Объём испытаний и расхождения описаны в [отчёте](verification.md).", ""]
    for group, title in families.items():
        lines.extend([f"## {title}", "", "| Имя или сигнатура | Источник в 4.13 | CmsDesk |", "|---|---|---|"])
        for n in sorted(k for k, g in groups.items() if g == group):
            state = "Есть" if n in builtin | grammar else "Нет"
            if n in partial:
                state = "Частично"
            if n == "LOAD":
                state = "Удалена в оригинале с 4.12"
            if n in {"MSGBOX", "WNDACTIVATE"}:
                state = "Расширение для местных сценариев"
            lines.append(f"| \x60{signatures.get(n,n)}\x60 | {', '.join(refs[n])} | {state} |")
        lines.append("")
    return "\n".join(lines)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("distribution", type=Path)
    parser.add_argument("executable", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(catalog(args.distribution.resolve(), args.executable.resolve()), encoding="utf-8")
