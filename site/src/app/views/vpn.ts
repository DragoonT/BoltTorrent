// Settings, VPN (views/settings/vpn/{top,now,week}.rs): on top stands whether the address is hidden, with one switch beside it; under that the last seven days and the VPNs there are.
// Both states of the block are drawn, the one over the other: the scene of the first page wipes between them (scripts/inside/vpn.ts).
import { btn, cx, each, ic } from '../kit';

/** The last seven days in 84 parts: 1 the VPN was there, 0 the program was closed, 2 the VPN was gone and the torrents waited */
export const week = Array.from({ length: 84 }, (_, i) => (i < 9 || i === 19 || i === 20 || i === 43 || i === 44 || (i > 65 && i < 69) || i === 78 || i === 79 ? 0 : i === 31 || i === 32 || i === 57 ? 2 : 1));
const vpns = [
  { icon: 'file-lock', name: 'nl-ams', on: 'Connected inside BoltTorrent', rest: 'WireGuard file', used: true }, { icon: 'network', name: 'Proton VPN', on: 'On', rest: 'adapter ProtonVPN, 10.2.0.2', used: false }, { icon: 'shield-check', name: 'Hiddify', on: 'On', rest: 'a proxy on this computer', used: false },
];
const block = (lost: boolean) => `<div ${cx('vp-block', lost && 'lost')}><div class="vp-now"><i>${ic(lost ? 'shield-x' : 'shield-check', 24, true)}</i><span><b>${lost ? 'The VPN is gone, the torrents wait' : 'Your address is hidden'}</b><span>${lost ? 'nl-ams: the VPN server does not answer. Nothing has gone around the VPN' : 'Peers see 185.65.134.12, not your usual address'}</span></span><span class="vp-switch"></span></div>
<div class="vp-facts">${each(lost ? [['nl-ams', 'doesn’t answer'], ['They go on by themselves', 'as soon as the VPN is back']] : [['nl-ams', 'answers in 38 ms'], ['Peers can get in', 'connections since the start: 14'], ['Without it the torrents wait', 'and go on when it is back']], ([a, b]) => `<span><b>${a}</b>${b}</span>`)}</div></div>`;
const head = (icon: string, t: string, side: string) => `<div class="vp-h">${ic(icon)}<b>${t}</b><span class="a-space"></span>${side}</div>`;
export const vpnPane = () => `<div class="vp"><div class="vp-top"><i>${ic('shield-check', 20)}</i><span><b>VPN</b><span>What your torrents go online through</span></span><i class="x">${ic('x')}</i></div>
<div class="vp-body"><div class="vp-two">${block(false)}${block(true)}</div>
${head('history', 'The last 7 days', '<span class="vp-said">Gone 2 times, for 4 h 24 min in all</span>')}
<div class="vp-week"><div class="vp-days">${each(week, (k) => `<i ${cx(k === 1 && 'on', k === 2 && 'gone')}></i>`)}</div><div class="vp-axis"><span>Sat, 19 Dec</span><span class="vp-when"></span><span>now</span></div></div>
${head('radar', 'Your VPNs', btn('Add', { icon: 'plus' }))}
<div class="vp-list">${each(vpns, (v) => `<div><i>${ic(v.icon)}</i><span><b>${v.name}</b><span class="vp-line"><em>${v.on}</em> · <span>${v.rest}</span></span></span>${v.used ? `${ic('pencil')}<b class="vp-used">In use</b>` : btn('Use')}</div>`)}</div></div></div>`;
