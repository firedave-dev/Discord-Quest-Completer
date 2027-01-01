export interface GameExecutable {
  is_launcher: boolean;
  name: string;
  os: string;
  filename?: string;
  path?: string;
  segments?: number;
  is_running?: boolean;
  /** The simulation is being started or stopped. */
  is_busy?: boolean;
  /** When the simulation closes by itself, in milliseconds (same as `Date.now()`). */
  stops_at?: number;
}
export interface Game {
    uid?: string;
    id: string;
    name: string;
    executables: GameExecutable[];
    aliases?: string[];
    themes?: string[];
    /** Names of the icon and banner files on Discord's image server. */
    icon_hash?: string | null;
    cover_image_hash?: string | null;
}
