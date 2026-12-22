// Every view of the window that is drawn: its name, the words for those who do not see it, and what draws it.
import { classic } from './classic';
import { tablo } from './tablo';

export interface View { t: string; alt: string; classic?: boolean; draw: (live?: boolean) => string }
export const views: Record<string, View> = {
  tablo: { t: 'The window, Tablo', alt: 'The BoltTorrent window in the Tablo look: big tiles with speeds on top, a list of eight torrents below, the details of one on the right', draw: tablo },
  classic: { t: 'The window, Classic', alt: 'The BoltTorrent window in the Classic look: menus and a toolbar on top, filters by status, category and tracker on the left, a table of eight torrents and tabs with the details of one below', classic: true, draw: classic },
};
