# Команды и конструкции

В таблице 149 разных имён из открытых разделов локальной CHM, словаря подсветки и дополнительных свидетельств. Словарь подсветки содержит 143 записи. Директивы, служебные переменные и группы констант перечислены в [обзоре](inventory.md).

Разделы с расширением .htm находятся внутри help.chm. Имена из словаря подсветки сами по себе не подтверждают исполнимость. Статус «Есть» означает наличие обработчика в CmsDesk. Объём испытаний и расхождения описаны в [отчёте](verification.md).

## Управление исполнением

| Имя или сигнатура | Источник в 4.13 | CmsDesk |
|---|---|---|
| `AND` | all_basic.htm, keywords.txt | Есть |
| `BREAK` | help/history.html, keywords.txt | Есть |
| `CASE(value)` | all_constr.htm, keywords.txt | Есть |
| `DEFAULT` | all_constr.htm, keywords.txt | Есть |
| `ELSE` | all_constr.htm#ELSE, keywords.txt | Есть |
| `END_CYC` | all_constr.htm, keywords.txt | Есть |
| `END_IF` | all_constr.htm, keywords.txt | Есть |
| `END_SUB` | all_constr.htm, keywords.txt | Есть |
| `END_SWITCH` | all_constr.htm, keywords.txt | Есть |
| `END_THREAD` | all_constr.htm, keywords.txt | Есть |
| `FOR($var [=value], expression, [step])` | all_constr.htm#FOR, keywords.txt | Есть |
| `GOSUB(name)` | пример test_big, keywords.txt | Есть |
| `IF(expression)` | all_constr.htm#IF, keywords.txt | Есть |
| `IF_KEYDOWN` | help/history.html, keywords.txt | Есть |
| `OR` | all_basic.htm, keywords.txt | Есть |
| `SETTHREAD(name, state)` | all_constr.htm#SETTHREAD, keywords.txt | Частично |
| `SUB(sub_name, [$par1, $par2, ...])` | all_constr.htm#SUB, keywords.txt | Частично |
| `SWITCH(var)` | all_constr.htm#SWITCH, keywords.txt | Есть |
| `THREAD(thread_name, [init_state])` | all_constr.htm#THREAD, keywords.txt | Частично |
| `WHILE(expression)` | all_constr.htm#WHILE, keywords.txt | Есть |
| `XOR` | all_basic.htm, keywords.txt | Есть |

## Данные и вычисления

| Имя или сигнатура | Источник в 4.13 | CmsDesk |
|---|---|---|
| `ABS(arg)` | all_var.htm#ABS, keywords.txt | Есть |
| `ARCCOS(arg)` | all_var.htm#ARCCOS, keywords.txt | Есть |
| `ARCSIN(arg)` | all_var.htm#ARCSIN, keywords.txt | Есть |
| `ARRPOP($var)` | all_var.htm#ARRPOP, keywords.txt | Есть |
| `ARRPUSH($var, value)` | all_var.htm#ARRPUSH, keywords.txt | Есть |
| `ARRSIZE($var)` | all_var.htm#ARRSIZE, keywords.txt | Есть |
| `ARRSORT($var)` | all_var.htm#ARRSORT, keywords.txt | Есть |
| `COS(arg)` | all_var.htm#COS, keywords.txt | Есть |
| `DEFINE($var, [value])` | all_var.htm#DEFINE, keywords.txt | Есть |
| `DIST(x1, y1, x2, y2)` | all_var.htm#DIST, keywords.txt | Есть |
| `GETVAR($var)` | all_var.htm#GETVAR, keywords.txt | Есть |
| `INC($var, [value])` | all_var.htm#INC, keywords.txt | Есть |
| `INT(num)` | all_var.htm#INT, keywords.txt | Есть |
| `NUM(value)` | all_basic.htm, примеры преобразований | Есть |
| `POW(arg, power)` | all_var.htm#POW, keywords.txt | Есть |
| `RND(from, to)` | all_var.htm#RND, keywords.txt | Есть |
| `RNDFROM(a, b, ...)` | all_var.htm#RNDFROM, keywords.txt | Есть |
| `ROUND(arg, prec)` | all_var.htm#ROUND, keywords.txt | Есть |
| `SETVAR($var, value)` | all_var.htm#SETVAR, keywords.txt | Есть |
| `SIN(arg)` | all_var.htm#SIN, keywords.txt | Есть |
| `SQRT(arg)` | all_var.htm#SQRT, keywords.txt | Есть |
| `STR(value)` | all_basic.htm, примеры преобразований | Есть |
| `UNDEFINE($var)` | all_var.htm#UNDEFINE, keywords.txt | Есть |

## Строки, обмен и файлы

| Имя или сигнатура | Источник в 4.13 | CmsDesk |
|---|---|---|
| `CHAR(code)` | all_str.htm#CHAR, keywords.txt | Есть |
| `FROMCLIP()` | all_str.htm#FROMCLIP, keywords.txt | Есть |
| `HTTPGET(url, [headers, ...])` | all_str.htm#HTTPGET, keywords.txt | Есть |
| `INIREAD(filename, parname, [section])` | all_str.htm#INIREAD, keywords.txt | Есть |
| `INIWRITE(filename, parname, value, [section])` | all_str.htm#INIWRITE, keywords.txt | Есть |
| `STRCONCAT(str1, str2, ...)` | all_str.htm#STRCONCAT, keywords.txt | Есть |
| `STRCUT(str, begin, size)` | all_str.htm#STRCUT, keywords.txt | Есть |
| `STRCUT2(str, begin, end)` | all_str.htm#STRCUT2 | Есть |
| `STRFILTER(str, set, mode)` | all_str.htm#STRFILTER, keywords.txt | Есть |
| `STRLEN(str)` | all_str.htm#STRLEN, keywords.txt | Есть |
| `STRMD5(str)` | all_str.htm#STRMD5 | Есть |
| `STRPOS(str, substr, [offset])` | all_str.htm#STRPOS, keywords.txt | Есть |
| `STRREADLN(file, str_n)` | all_str.htm#STRREADLN, keywords.txt | Есть |
| `STRREPLACE(str, find, replace)` | all_str.htm#STRREPLACE, keywords.txt | Есть |
| `STRSEPARATE(str, substr, $arr)` | all_str.htm#STRSEPARATE, keywords.txt | Есть |
| `STRWRITELN(file, str, [rewrite])` | all_str.htm#STRWRITELN, keywords.txt | Есть |
| `TFCLEAR(file, [delete])` | all_str.htm#TFCLEAR, keywords.txt | Есть |
| `TFCOUNT(file)` | all_str.htm#TFCOUNT, keywords.txt | Есть |
| `TFDELETE(file, str_n)` | all_str.htm#TFDELETE, keywords.txt | Есть |
| `TFREAD(file, str_n)` | all_str.htm#TFREAD, keywords.txt | Есть |
| `TFREADARR(file, $arr)` | all_str.htm#TFREADARR, keywords.txt | Есть |
| `TFWRITE(file, str, [str_n])` | all_str.htm#TFWRITE, keywords.txt | Есть |
| `TFWRITEARR(file, $arr)` | all_str.htm#TFWRITEARR, keywords.txt | Есть |
| `TOCLIP(str)` | all_str.htm#TOCLIP, keywords.txt | Есть |

## Сценарий и система

| Имя или сигнатура | Источник в 4.13 | CmsDesk |
|---|---|---|
| `CALL("filename", par1, ...)` | all_script.htm#CALL, keywords.txt | Нет |
| `DIALOGBOX(message, buttons, [icon])` | all_script.htm#DIALOGBOX, keywords.txt | Есть |
| `EXECUTE(filename, [param])` | all_script.htm#EXECUTE, keywords.txt | Есть |
| `GETDIRLIST($arr, [dir])` | all_script.htm#GETDIRLIST, keywords.txt | Есть |
| `GETFILELIST($arr, [dir])` | all_script.htm#GETFILELIST, keywords.txt | Есть |
| `GOTO(label)` | all_script.htm#GOTO, keywords.txt | Есть |
| `HALT([close])` | all_script.htm#HALT, keywords.txt | Есть |
| `INPUTBOX(message, default, [delay])` | all_script.htm#INPUTBOX, keywords.txt | Есть |
| `RADIOBOX(message, radio1, ...)` | all_script.htm#RADIOBOX, keywords.txt | Есть |
| `READMEM(pid, addr, [size])` | all_script.htm#READMEM, keywords.txt | Нет |
| `WAIT(delay)` | all_script.htm#WAIT, keywords.txt | Есть |
| `WAITMS(delay)` | all_script.htm#WAITMS, keywords.txt | Есть |
| `WRITEMEM(pid, addr, value, [size])` | all_script.htm#WRITEMEM, keywords.txt | Нет |

## Окна Windows

| Имя или сигнатура | Источник в 4.13 | CmsDesk |
|---|---|---|
| `GETMESSAGE(wParam, lParam, [isnew])` | all_winapi.htm#GETMESSAGE, keywords.txt | Частично |
| `HGET(x, y)` | all_winapi.htm#HGET, keywords.txt | Есть |
| `HGETPID(hwnd)` | all_winapi.htm#HGETPID, keywords.txt | Есть |
| `HGETTEXT(hwnd)` | all_winapi.htm#HGETTEXT, keywords.txt | Частично |
| `HSET(hwnd, state)` | all_winapi.htm#HSET, keywords.txt | Есть |
| `HSETTEXT(hwnd, text)` | all_winapi.htm#HSETTEXT, keywords.txt | Частично |
| `POSTMESSAGE(hwnd, message, wParam, lParam)` | all_winapi.htm#SENDPOST, keywords.txt | Частично |
| `SENDMESSAGE(hwnd, message, wParam, lParam)` | all_winapi.htm#SENDPOST, keywords.txt | Частично |
| `WNDBUMP(hwnd)` | all_winapi.htm#WNDBUMP, keywords.txt | Частично |
| `WNDFIND(title, [begin])` | all_winapi.htm#WNDFIND, keywords.txt | Есть |
| `WNDGETINFO(hwnd, $var1, $var2, $var3, $var4)` | all_winapi.htm#WNDGETINFO, keywords.txt | Есть |
| `WNDPOS(hwnd, x, y)` | all_winapi.htm#WNDPOS, keywords.txt | Есть |
| `WNDSETINFO(hwnd, $var1, $var2, $var3, $var4)` | all_winapi.htm#WNDSETINFO, keywords.txt | Есть |
| `WNDSIZE(hwnd, w, h)` | all_winapi.htm#WNDSIZE, keywords.txt | Есть |
| `WNDSTATE(hwnd, state)` | all_winapi.htm#WNDSTATE, keywords.txt | Есть |

## Мышь

| Имя или сигнатура | Источник в 4.13 | CmsDesk |
|---|---|---|
| `DBLCLICK(x, y)` | all_mouse.htm#DBLCLICK, keywords.txt | Есть |
| `LCLICK(x, y)` | all_mouse.htm#LCLICK, keywords.txt | Есть |
| `LDOWN(x, y)` | all_mouse.htm#LDOWN, keywords.txt | Есть |
| `LUP(x, y)` | all_mouse.htm#LUP, keywords.txt | Есть |
| `MCLICK(x, y)` | all_mouse.htm#MCLICK, keywords.txt | Есть |
| `MDOWN(x, y)` | all_mouse.htm#MCLICK, keywords.txt | Есть |
| `MOVE(x, y)` | all_mouse.htm#MOVE, keywords.txt | Есть |
| `MOVER(rx, ry)` | all_mouse.htm#MOVER, keywords.txt | Есть |
| `MUP(x, y)` | all_mouse.htm#MCLICK, keywords.txt | Есть |
| `RCLICK(x, y)` | all_mouse.htm#RCLICK, keywords.txt | Есть |
| `RDOWN(x, y)` | all_mouse.htm#RCLICK, keywords.txt | Есть |
| `RUP(x, y)` | all_mouse.htm#RCLICK, keywords.txt | Есть |
| `WHEELDOWN([mult])` | all_mouse.htm#WHEELDOWN, keywords.txt | Есть |
| `WHEELUP([mult])` | all_mouse.htm#WHEELUP, keywords.txt | Есть |

## Клавиатура

| Имя или сигнатура | Источник в 4.13 | CmsDesk |
|---|---|---|
| `GETKBLAYOUT(hwnd)` | all_keyboard.htm#GETKBLAYOUT, keywords.txt | Частично |
| `GETKEYSDOWN($arr)` | all_keyboard.htm#GETKEYSDOWN, keywords.txt | Есть |
| `ISKEYDOWN(keycode)` | all_keyboard.htm#ISKEYDOWN, keywords.txt | Есть |
| `KEYDOWN(keycode)` | all_keyboard.htm#KEYDOWN, keywords.txt | Есть |
| `KEYPRESS(keycode)` | all_keyboard.htm#KEYPRESS, keywords.txt | Есть |
| `KEYSTRING(keystring, [delay])` | all_keyboard.htm#KEYSTRING, keywords.txt | Частично |
| `KEYUP(keycode)` | all_keyboard.htm#KEYUP, keywords.txt | Есть |
| `SETKBLAYOUT(hwnd, lang)` | all_keyboard.htm#SETKBLAYOUT, keywords.txt | Частично |

## Экран

| Имя или сигнатура | Источник в 4.13 | CmsDesk |
|---|---|---|
| `COLORB(color)` | all_screen.htm#COLORRGB, keywords.txt | Есть |
| `COLORG(color)` | all_screen.htm#COLORRGB, keywords.txt | Есть |
| `COLORGEN(red, green, blue)` | all_screen.htm#COLORGEN, keywords.txt | Есть |
| `COLORMODE(mode, [x1, y1, x2, y2])` | all_screen.htm#COLORMODE, keywords.txt | Частично |
| `COLORR(color)` | all_screen.htm#COLORRGB, keywords.txt | Есть |
| `GETSCREEN([x1, y1, x2, y2])` | all_screen.htm#GETSCREEN, keywords.txt | Частично |
| `IF_PICTURE_IN(x, y, x2, y2, file, [bgcolor], [currency])` | all_screen.htm#IF_PICTURE_IN, keywords.txt | Есть |
| `IF_PIXEL_IN(x, y, x2, y2, color1, ...)` | all_screen.htm#IF_PIXEL_IN, keywords.txt | Есть |
| `PXL(x, y)` | all_screen.htm#PXL, keywords.txt | Есть |
| `PXLCOUNT(x, y, x2, y2, color)` | all_screen.htm#PXLCOUNT, keywords.txt | Есть |
| `PXLCRC(x, y, x2, y2)` | all_screen.htm#PXLCRC, keywords.txt | Частично |
| `PXLREPLACE(x, y, x2, y2, color, newcolor)` | all_screen.htm#PXLREPLACE, keywords.txt | Есть |
| `PXLXOR(x, y, x2, y2)` | all_screen.htm#PXLXOR, keywords.txt | Есть |
| `SCANPICTURE($var, x, y, x2, y2, file, [bgcolor], [currency])` | all_screen.htm#SCANPICTURE, keywords.txt | Есть |
| `SCANPXL($var, x, y, x2, y2, color)` | all_screen.htm#SCANPXL, keywords.txt | Есть |
| `SCREENSHOT([pref])` | all_screen.htm#SCREENSHOT, keywords.txt | Есть |
| `SCREENSHOTEX(x1, y1, x2, y2, [pref], [format])` | all_screen.htm#SCREENSHOTEX, keywords.txt | Есть |
| `SCREENSHOTFIX(x1, y1, x2, y2, path, [format])` | all_screen.htm#SCREENSHOTFIX, keywords.txt | Есть |

## Вывод

| Имя или сигнатура | Источник в 4.13 | CmsDesk |
|---|---|---|
| `BEEP(freq, [time])` | all_output.htm#BEEP, keywords.txt | Есть |
| `HINTPOPUP(message, [title])` | all_output.htm#HINTPOPUP, keywords.txt | Частично |
| `LOGCLEAR()` | all_output.htm#LOGCLEAR, keywords.txt | Есть |
| `LOGSHOW(show, [x, y])` | all_output.htm#LOGSHOW, keywords.txt | Частично |
| `LOGWRITE(str, ...)` | all_output.htm#LOGWRITE, keywords.txt | Есть |
| `PRINT(value, …)` | all_output.htm#LOGWRITE, keywords.txt | Есть |
| `SOUND(file)` | all_output.htm#SOUND, keywords.txt | Есть |

## Другие свидетельства

| Имя или сигнатура | Источник в 4.13 | CmsDesk |
|---|---|---|
| `HTTPPOST` | keywords.txt | Нет |
| `IF_TIME` | keywords.txt | Нет |
| `LOAD` | keywords.txt | Удалена в оригинале с 4.12 |
| `MSGBOX(text)` | локальный сценарий, расширение CmsDesk | Расширение для местных сценариев |
| `TRAYSAY` | keywords.txt | Нет |
| `WNDACTIVATE(hwnd)` | локальный сценарий, расширение CmsDesk | Расширение для местных сценариев |
