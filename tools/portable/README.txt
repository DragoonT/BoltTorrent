BoltTorrent, the portable copy
==============================

BoltTorrent keeps everything of its own in this folder, bolttorrent-data: the list of
torrents, the settings, the statistics. Carry it together with bolttorrent.exe. What you
download goes to the folders you choose, not here.

A new version: quit BoltTorrent and unpack the new zip over the old files. Do not delete
this folder: your list is in it.

You have a list in %APPDATA%\bolttorrent already (the portable copy kept it there up to
version 2.9.0)? As long as this folder holds no list and no config.toml, BoltTorrent goes on using that one,
unless BoltTorrent is also installed on this computer: then the list there belongs to the
installed one. To move it here:

  1. Quit BoltTorrent (right-click its icon in the tray, Quit).
  2. Press Win+R, type %APPDATA%\bolttorrent and press Enter.
  3. Move everything from there into this folder. Move, do not copy: two copies of one list
     would seed the same torrents twice.
  4. Start bolttorrent.exe.

If you wrote a line data_dir into config.toml, the list is in the folder named there and
BoltTorrent goes on using it. To have it here too, move everything from that folder as well
and delete the line.

Saved passwords (mail, remote servers) can be read only by the same Windows user on the same
computer. On another one, type them again.

If you delete this folder, BoltTorrent keeps its list in %APPDATA%\bolttorrent.


BoltTorrent, переносная копия
=============================

Всё своё BoltTorrent хранит в этой папке, bolttorrent-data: список раздач, настройки,
статистику. Переносите её вместе с bolttorrent.exe. Скачанное лежит не здесь, а в папках,
которые вы выбрали.

Новая версия: закройте BoltTorrent и распакуйте новый архив поверх старых файлов. Эту папку
не удаляйте: в ней ваш список.

Список уже есть в %APPDATA%\bolttorrent (до версии 2.9.0 включительно переносная копия
хранила его там)? Пока в этой папке списка нет, BoltTorrent берёт тот. Исключение: на
компьютере есть и установленный BoltTorrent, тогда тот список принадлежит ему. Чтобы
перенести список сюда:

  1. Закройте BoltTorrent (правой кнопкой по значку в трее, «Выход»).
  2. Нажмите Win+R, введите %APPDATA%\bolttorrent и нажмите Enter.
  3. Перенесите всё оттуда в эту папку. Именно перенесите, а не скопируйте: две копии одного
     списка раздавали бы одни и те же торренты дважды.
  4. Запустите bolttorrent.exe.

Если вы вписали в config.toml строку data_dir, список лежит в папке, которую она называет, и
BoltTorrent берёт его оттуда. Чтобы и он был здесь, перенесите сюда всё и из той папки, а
строку удалите.

Сохранённые пароли (почта, удалённые серверы) читаются только у того же пользователя Windows
на том же компьютере. На другом введите их заново.

Если удалить эту папку, BoltTorrent будет хранить список в %APPDATA%\bolttorrent.
