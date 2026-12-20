import type {
  AppAudioSession,
  AuroraPresetId,
  ClipboardItem,
  ModuleId,
  NotificationItem,
  RichClipboardCard,
  ShelfFileItem,
  ThemeId,
  TodoItem,
  TrackItem,
  ViewId,
  ViewSpec,
  WaterHourBucket,
} from './types';

export const VIEW_CONFIG: Record<ViewId, ViewSpec> = {
  home: { id: 'home', label: 'Home', w: 576, h: 192, r: 30, timerMs: 0, isModule: true, hasAurora: true, maxLift: 0.44 },
  music: { id: 'music', label: 'Music', w: 504, h: 192, r: 30, timerMs: 0, isModule: true, hasAurora: true, maxLift: 0.56 },
  lyrics: { id: 'lyrics', label: 'Lyrics Split', w: 608, h: 192, r: 30, timerMs: 0, isModule: true, hasAurora: true, maxLift: 0.44 },
  audio: { id: 'audio', label: 'Audio Mixer', w: 504, h: 200, r: 30, timerMs: 0, isModule: true, hasAurora: false, maxLift: 0 },
  pomodoro: { id: 'pomodoro', label: 'Pomodoro', w: 504, h: 192, r: 30, timerMs: 0, isModule: true, hasAurora: false, maxLift: 0 },
  camera: { id: 'camera', label: 'Face Camera', w: 276, h: 336, r: 30, timerMs: 0, isModule: true, hasAurora: false, maxLift: 0 },
  water: { id: 'water', label: 'Water', w: 504, h: 192, r: 30, timerMs: 0, isModule: true, hasAurora: false, maxLift: 0 },
  shelf: { id: 'shelf', label: 'Tray', w: 504, h: 192, r: 30, timerMs: 0, isModule: true, hasAurora: false, maxLift: 0 },
  todo: { id: 'todo', label: 'Todo', w: 504, h: 192, r: 30, timerMs: 0, isModule: true, hasAurora: false, maxLift: 0 },
  telemetry: { id: 'telemetry', label: 'System Stats', w: 520, h: 200, r: 30, timerMs: 0, isModule: true, hasAurora: false, maxLift: 0 },
  ai: { id: 'ai', label: 'Ask Luixiang', w: 520, h: 212, r: 30, timerMs: 0, isModule: false, hasAurora: true, maxLift: 0.72 },
  dict_listening: { id: 'dict_listening', label: 'Dictation Card', w: 420, h: 172, r: 28, timerMs: 0, isModule: false, hasAurora: true, maxLift: 0.80 },
  dict_compact: { id: 'dict_compact', label: 'Dictation Pill', w: 236, h: 40, r: 20, timerMs: 0, isModule: false, hasAurora: true, maxLift: 0.90 },
  dict_cleanup: { id: 'dict_cleanup', label: 'AI Cleanup', w: 344, h: 58, r: 25, timerMs: 0, isModule: false, hasAurora: true, maxLift: 0.44 },
  dict_pasted: { id: 'dict_pasted', label: 'Smart Paste', w: 304, h: 46, r: 23, timerMs: 0, isModule: false, hasAurora: false, maxLift: 0 },
  notif: { id: 'notif', label: 'Notification', w: 348, h: 60, r: 25, timerMs: 4500, isModule: false, hasAurora: false, maxLift: 0 },
  queue: { id: 'queue', label: 'Notificaciones', w: 424, h: 228, r: 28, timerMs: 0, isModule: false, hasAurora: false, maxLift: 0 },
  agents: { id: 'agents', label: 'Agent Approval', w: 456, h: 204, r: 30, timerMs: 0, isModule: false, hasAurora: true, maxLift: 0.48 },
  pill: { id: 'pill', label: 'Lyrics Pill', w: 388, h: 48, r: 24, timerMs: 0, isModule: false, hasAurora: true, maxLift: 0.86 },
};

export const MODULE_ORDER: ModuleId[] = [
  'home',
  'music',
  'audio',
  'pomodoro',
  'camera',
  'shelf',
  'telemetry',
  'todo',
  'water',
];

export const THEMES: Array<{
  id: ThemeId;
  label: string;
  bgHex: string;
  accentHex: string;
  blurPx: number;
}> = [
  { id: 'oled', label: 'OLED', bgHex: '#000000', accentHex: '#818CF8', blurPx: 0 },
];

export const TRACKS: TrackItem[] = [
  {
    id: 'night-lotus',
    title: 'Night Lotus',
    artist: 'Kurogane Synth',
    duration: 218,
    bpm: 108,
    groove: 'synthwave',
    palette: ['#D946EF', '#8B5CF6', '#EC4899', '#A855F7', '#F472B6'],
    art: ['#3B0764', '#A21CAF', '#EC4899'],
    lyrics: [
      'velvet static in the air',
      'night lotus blooming slow',
      'neon shadows on the glass',
      'drift where the currents go',
    ],
  },
  {
    id: 'paper-sky',
    title: 'Paper Sky',
    artist: 'Lumen Coast',
    duration: 256,
    bpm: 94,
    groove: 'chill',
    palette: ['#3B82F6', '#38BDF8', '#6366F1', '#0EA5E9', '#7DD3FC'],
    art: ['#0F172A', '#1D4ED8', '#38BDF8'],
    lyrics: [
      'every wing a little song',
      'that carries us along',
      'across the quiet bay at dawn',
      'until the harbor lights are gone',
    ],
  },
  {
    id: 'hurricane',
    title: 'Flower in a Hurricane',
    artist: 'Vice Waves',
    duration: 232,
    bpm: 124,
    groove: 'driving',
    palette: ['#7A63FF', '#E12BC6', '#FF8A5B', '#C026D3', '#FB7185'],
    art: ['#2E1065', '#C826B3', '#FF8A5B'],
    lyrics: [
      'violet rain on midnight glass',
      'flower in a hurricane',
      'palm trees leaning to the coast',
      'holding steady through the storm',
    ],
  },
  {
    id: 'solstice-echo',
    title: 'Solstice Echo',
    artist: 'Winter Pine',
    duration: 198,
    bpm: 86,
    groove: 'ambient',
    palette: ['#34D399', '#E5C17B', '#10B981', '#FBBF24', '#6EE7B7'],
    art: ['#06281E', '#15803D', '#E5C17B'],
    lyrics: [
      'lanterns glow beneath the frost',
      'solstice echo in the pines',
      'quiet snow along the ridge',
      'gold and emerald align',
    ],
  },
];

export const AURORA_PRESETS: Record<Exclude<AuroraPresetId, 'theme' | 'custom'>, [string, string, string, string, string]> = {
  iridescent: ['#60A5FA', '#818CF8', '#A78BFA', '#C084FC', '#93C5FD'],
  ice: ['#38BDF8', '#22D3EE', '#818CF8', '#0EA5E9', '#67E8F9'],
  mono: ['#F4F4F5', '#A1A1AA', '#E4E4E7', '#71717A', '#D4D4D8'],
};

export const THEME_AURORA: Record<ThemeId, [string, string, string, string, string]> = {
  oled: ['#3B82F6', '#60A5FA', '#818CF8', '#6366F1', '#93C5FD'],
  liquid_glass: ['#3B82F6', '#60A5FA', '#818CF8', '#6366F1', '#93C5FD'],
};

export const AMBIENT_SAPPHIRE_HORIZON: [string, string, string, string, string] = [
  '#1E3A8A',
  '#2563EB',
  '#3B82F6',
  '#4F46E5',
  '#60A5FA',
];

export const DICTATION_PHRASE =
  'Set a timer for ten minutes and remind me to water the plants';

export const INITIAL_QUEUE: NotificationItem[] = [];

export const INITIAL_SHELF_FILES: ShelfFileItem[] = [];

export const INITIAL_CLIPBOARD: ClipboardItem[] = [
  { id: 1, text: '482-910', time: '2m' },
  { id: 2, text: 'cubic-bezier(0.22, 1, 0.36, 1)', time: '11m' },
  { id: 3, text: 'stiffness: 180.0, damping: 14.0', time: '19m' },
];

export const INITIAL_TODOS: TodoItem[] = [];

export const INITIAL_WATER_HOURLY: WaterHourBucket[] = [
  { h: '09', ml: 250 },
  { h: '10', ml: 150 },
  { h: '11', ml: 200 },
  { h: '12', ml: 200 },
  { h: '13', ml: 0 },
  { h: '14', ml: 0 },
  { h: '15', ml: 0 },
  { h: '16', ml: 0 },
];

export const AI_CHIPS = [
  "Summarize today's focus plan",
  'Port spring physics to Rust',
  'Explain NATM support',
];

export const INITIAL_APP_AUDIO_SESSIONS: AppAudioSession[] = [
  { id: 'spotify', name: 'Spotify', channel: 'output', volume: 84, muted: false, accent: '#34D399', glyph: 'music' },
  { id: 'discord', name: 'Discord', channel: 'output', volume: 100, muted: false, accent: '#818CF8', glyph: 'call' },
  { id: 'browser', name: 'Edge Browser', channel: 'output', volume: 60, muted: false, accent: '#38BDF8', glyph: 'browser' },
  { id: 'podcasts', name: 'YouTube Music', channel: 'output', volume: 80, muted: false, accent: '#C084FC', glyph: 'podcast' },
  { id: 'mic-main', name: 'Shure MV7 USB', channel: 'input', volume: 78, muted: false, accent: '#34D399', glyph: 'mic' },
  { id: 'mic-discord', name: 'Discord Voice', channel: 'input', volume: 92, muted: false, accent: '#818CF8', glyph: 'call' },
  { id: 'mic-obs', name: 'OBS Capture', channel: 'input', volume: 64, muted: false, accent: '#38BDF8', glyph: 'browser' },
];

export const INITIAL_RICH_CLIPBOARD: RichClipboardCard[] = [
  {
    id: 101,
    kind: 'text',
    title: 'Launch review moved to 10:00. Same room.',
    content: 'Launch review moved to 10:00. Same room.',
    sourceApp: 'Notes',
    time: '40s ago',
    pinned: true,
  },
  {
    id: 102,
    kind: 'image',
    title: 'Horizon_OLED_Wallpaper.png',
    content: 'Horizon_OLED_Wallpaper.png (3840×2160)',
    sourceApp: 'Snipping Tool',
    time: '2m ago',
    imageGradient: ['#0F172A', '#1D4ED8', '#F59E0B'],
  },
  {
    id: 103,
    kind: 'link',
    title: 'https://learn.microsoft.com/windows/win32/coreaudio/wasapi',
    content: 'https://learn.microsoft.com/windows/win32/coreaudio/wasapi',
    sourceApp: 'Edge',
    time: '6m ago',
  },
  {
    id: 104,
    kind: 'color',
    title: '#1219ED',
    content: '#1219ED',
    sourceApp: 'Color Picker',
    time: '9m ago',
    colorHex: '#1219ED',
  },
  {
    id: 105,
    kind: 'code',
    title: 'IAudioSessionManager2::GetSessionEnumerator',
    content: 'let vol: ISimpleAudioVolume = session.cast()?;\nvol.SetMasterVolume(0.84, &GUID::zeroed())?;',
    sourceApp: 'VS Code',
    time: '14m ago',
  },
  {
    id: 106,
    kind: 'color',
    title: '#F59E0B',
    content: '#F59E0B',
    sourceApp: 'Color Picker',
    time: '21m ago',
    colorHex: '#F59E0B',
  },
];

export function formatMmSs(sec: number): string {
  const safe = Math.max(0, Math.floor(sec));
  return `${String(Math.floor(safe / 60)).padStart(2, '0')}:${String(safe % 60).padStart(2, '0')}`;
}

