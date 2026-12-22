// Awards shown on the home page: names and conditions as the app words them, animations from the app.
// `still` is the moment of the animation drawn for the still picture (0 to 1).
export type Award = { id: string; name: string; how: string; still?: number };

export const awards: Award[] = [
  { id: 'first_copy', name: 'First seed', how: 'Give away one whole copy of a torrent' },
  { id: 'ratio_10', name: 'Tenfold', how: 'Reach ratio 10 on one torrent' },
  { id: 'night_100', name: 'Lighthouse', how: '100 nights with upload' },
  { id: 'down_10t', name: 'Dragon’s hoard', how: 'Download 10 TB in all' },
  { id: 'rescuer', name: 'Rescuer', how: 'Give a whole copy of a torrent that has one seed at most' },
  { id: 'streak_30', name: 'Marathon', how: 'Upload 30 days in a row' },
  { id: 'night_owl', name: 'Night owl', how: '30 nights with upload' },
  { id: 'last_seed', name: 'Last seed', how: 'Seed a torrent for 24 hours as its only seed' },
  { id: 'down_1t', name: 'Full pantry', how: 'Download 1 TB in all' },
  { id: 'veteran_2', name: 'Two years', how: 'Two years since the first day in the history' },
  { id: 'crowd_100', name: 'Crowd', how: '100 peers connected at once' },
  { id: 'copies_1000', name: 'A thousand copies', how: 'Give away 1000 copies, all torrents together' },
  { id: 'up_1t', name: 'Terabyte', how: 'Upload 1 TB in all' },
  { id: 'hidden', name: '19 more are secret', how: 'They stay under a cloth until you earn them' },
];
