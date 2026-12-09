import { BANK, CAL, CIVIC, ECON, LOVE, POL, STOCK, TRANSIT, VENTURE } from '../kinds.js';

export const LIFE_EVENTS = [...new Set([...LOVE, ...CAL, 'death', 'newcomer', 'job_change', 'promotion'])];
export const HIGHLIGHTS = [...new Set([...LIFE_EVENTS, ...BANK, ...CIVIC, ...ECON, ...POL, ...STOCK, ...TRANSIT, ...VENTURE])];
