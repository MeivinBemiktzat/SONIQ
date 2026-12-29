export type Id = number;
export interface TempoPt { beat: number; bpm: number }
export interface Note { id: Id; p: number; s: number; d: number; v: number }
export interface Take { buf: Id; off: number }
export interface Clip {
  id: Id; kind: 'audio' | 'midi'; name: string; start: number; /** audio: seconds, midi: beats */ dur: number; mute?: boolean; color?: string;
  // audio
  buf: Id; off: number; rate: number; gain: number; pan: number; fin: number; fout: number; cin: number; cout: number; rev?: boolean; loop?: number; takes?: Take[]; take?: number;
  // midi
  notes: Note[]; loopLen?: number;
}
export interface FxSlot { uid: Id; type: string; on: boolean; sc: Id; params: Record<string, number> }
export interface AutoPt { b: number; v: number }
export interface Auto { target: string; pts: AutoPt[] }
export interface SendT { dest: Id; db: number; pre: boolean }
export interface InstT { type: string; params: Record<string, number>; /** project audio for the sampler and for imported sound fonts */ sample?: Id; /** recorded instrument from the sound library */ lib?: string; zones?: number[][]; /** drum pads replaced by a library sound (text) or project audio (number) */ pads?: Record<number, string | Id>; label?: string }
export type TrackKind = 'audio' | 'inst' | 'bus' | 'master';
export interface Track {
  id: Id; name: string; kind: TrackKind; color: string; vol: number; pan: number; mute: boolean; solo: boolean; arm: boolean; mon: boolean; input: 'stereo' | 'left' | 'right';
  out: Id; sends: SendT[]; fx: FxSlot[]; inst: InstT | null; clips: Clip[]; autos: Auto[]; h: number; lane: string | null;
  /** audio stand-in rendered by "freeze" */ frozen?: { buf: Id; start: number } | null;
}
export interface Marker { id: Id; beat: number; name: string; chapter?: boolean }
export interface Word { w: string; s: number; e: number }
export interface BufMeta { id: Id; name: string; sr: number; len: number; ch: number; /** library sound it was copied from */ lib?: string }
export interface Project {
  v: 1; id: string; name: string; created: number; tempo: TempoPt[]; num: number; den: number; key: number; scale: number; tracks: Track[]; markers: Marker[];
  loop: { on: boolean; start: number; end: number }; notes: string; buffers: Record<number, BufMeta>; transcripts: Record<number, Word[]>; nextId: number;
}
export interface PDef { id: string; name: string; min: number; max: number; def: number; unit: string; log: boolean; choices: string[] }
export interface Kind { id: string; name: string; cat: string; desc: string; params: PDef[] }
/** One engine call: function, arguments (null = element count), optional data and stride */
export type Call = [string, (number | null)[], Float64Array | null, number];
