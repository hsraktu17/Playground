// Floor plans for every kind of building in Eden. A plan is a footprint (W × D metres) and a list of floors;
// each floor is a list of zones [x0, z0, x1, z1, kind, opts] in fractions of the footprint. `buildFloor` fills
// each zone with the furniture its kind calls for, draws the walls between zones (with doorways) and returns
// the spots where people can be: at a desk, in a bed, behind a counter, in a pew…
import * as THREE from 'three';
import * as F from './furniture.js';
import { VEHICLES, vehiclePlan, fillVehicleZone, vehicleShell } from './vehicles.js';

export const STOREY = 3.4;

/** A company's trade, read from its name: what its floors are for. */
function trade(name = '') {
  const n = name.toLowerCase();
  if (/pantry|bakery|kitchen|food|farm|dairy|brew/.test(n)) return 'food';
  if (/candle|soap|pottery|craft|textile|weav/.test(n)) return 'craft';
  if (/light|lamp|electr|power|battery/.test(n)) return 'electric';
  if (/wheel|cart|motor|bike|cycle/.test(n)) return 'wheels';
  if (/game|soft|tech|digital|app|studio/.test(n)) return 'studio';
  if (/press|print|book|paper|almanac|news/.test(n)) return 'press';
  if (/apothecary|pharm|health|remed|herb/.test(n)) return 'apothecary';
  return 'workshop';
}

const office = (name, extra = []) => ({ name, zones: [[0, 0, 0.62, 1, 'open_office', { open: true }], [0.62, 0, 1, 0.45, 'meeting'], [0.62, 0.45, 1, 0.72, 'lounge', { open: true }], [0.62, 0.72, 1, 1, 'core'], ...extra] });
const execFloor = name => ({ name, zones: [[0, 0, 0.33, 0.5, 'exec'], [0.33, 0, 0.66, 0.5, 'exec'], [0.66, 0, 1, 0.5, 'meeting', { big: true }], [0, 0.5, 0.45, 1, 'lounge', { open: true }], [0.45, 0.5, 0.75, 1, 'exec'], [0.75, 0.5, 1, 1, 'core']] });
const lobby = (name, extra) => ({ name, zones: [[0, 0, 0.6, 1, 'reception', { open: true }], [0.6, 0, 1, 0.55, extra || 'cafe'], [0.6, 0.55, 1, 1, 'core']] });

/** The plan for a place: its footprint and its floors, ground first. */
export function planFor(role, place = {}) {
  if (VEHICLES.has(role)) return vehiclePlan(role, place);
  const people = Math.max((place.here || []).length, (place.staff || []).length, place.residents || 0);
  const many = (per, lo, hi) => Math.max(lo, Math.min(hi, Math.ceil(people / per)));
  switch (role) {
    case 'tech_works': return { W: 30, D: 20, floors: [lobby('Lobby & café'), office('Engineering'), office('Product & design'), ...(people > 30 ? [office('Sales & support')] : []), execFloor('Leadership')] };
    case 'company': case 'venture': case 'workshop': case 'mill': case 'factory': {
      const t = trade(place.name), floors = [];
      const shop = [0, 0.7, 0.45, 1, 'shop', { small: true }];
      if (t === 'food') floors.push({ name: 'Kitchen & bakery', zones: [[0, 0, 0.6, 0.6, 'kitchen'], [0.6, 0, 1, 0.6, 'storage'], shop, [0.45, 0.7, 0.75, 1, 'packing'], [0.75, 0.6, 1, 1, 'core']] });
      else if (t === 'studio') floors.push({ name: 'Studio floor', zones: [[0, 0, 0.6, 1, 'open_office', { open: true }], [0.6, 0, 1, 0.4, 'arcade', { small: true }], [0.6, 0.4, 1, 0.75, 'lounge', { open: true }], [0.6, 0.75, 1, 1, 'core']] });
      else if (t === 'press') floors.push({ name: 'Print hall', zones: [[0, 0, 0.65, 0.7, 'press'], [0.65, 0, 1, 0.7, 'storage'], shop, [0.45, 0.7, 0.75, 1, 'packing'], [0.75, 0.7, 1, 1, 'core']] });
      else if (t === 'apothecary') floors.push({ name: 'Dispensary & lab', zones: [[0, 0, 0.55, 0.65, 'lab'], [0.55, 0, 1, 0.65, 'storage'], [0, 0.65, 0.75, 1, 'shop', { pharmacy: true }], [0.75, 0.65, 1, 1, 'core']] });
      else if (t === 'wheels') floors.push({ name: 'Assembly hall', zones: [[0, 0, 1, 0.62, 'assembly', { bikes: true }], shop, [0.45, 0.62, 0.75, 1, 'storage'], [0.75, 0.62, 1, 1, 'core']] });
      else floors.push({ name: t === 'electric' ? 'Workshop & test bench' : 'Workshop', zones: [[0, 0, 0.65, 0.65, 'workshop'], [0.65, 0, 1, 0.65, t === 'electric' ? 'lab' : 'storage'], shop, [0.45, 0.65, 0.75, 1, 'packing'], [0.75, 0.65, 1, 1, 'core']] });
      floors.push({ name: 'Offices', zones: [[0, 0, 0.55, 1, 'open_office', { open: true }], [0.55, 0, 1, 0.4, 'exec'], [0.55, 0.4, 1, 0.75, 'meeting'], [0.55, 0.75, 1, 1, 'core']] });
      return { W: 24, D: 16, floors };
    }
    case 'home': {
      const n = many(6, 2, 7), floors = [];
      for (let k = 0; k < n; k++) floors.push({ name: k === 0 ? 'Ground floor flats' : `Floor ${k} flats`, zones: [[0, 0, 0.4, 1, 'flat'], [0.4, 0, 0.6, 0.45, 'core'], [0.4, 0.45, 0.6, 1, 'hall', { open: true }], [0.6, 0, 1, 1, 'flat']] });
      return { W: 24, D: 14, floors };
    }
    case 'estate': return { W: 22, D: 16, floors: [{ name: 'Living rooms', zones: [[0, 0, 0.5, 0.6, 'living'], [0.5, 0, 1, 0.6, 'dining_room'], [0, 0.6, 0.4, 1, 'kitchen'], [0.4, 0.6, 0.75, 1, 'library'], [0.75, 0.6, 1, 1, 'core']] }, { name: 'Bedrooms', zones: [[0, 0, 0.5, 0.6, 'bedroom', { double: true }], [0.5, 0, 1, 0.6, 'bedroom'], [0, 0.6, 0.4, 1, 'bath'], [0.4, 0.6, 0.75, 1, 'bedroom'], [0.75, 0.6, 1, 1, 'core']] }] };
    case 'hotel': { const f = [{ name: 'Lobby & restaurant', zones: [[0, 0, 0.45, 1, 'reception', { open: true }], [0.45, 0, 1, 0.6, 'dining'], [0.45, 0.6, 0.8, 1, 'kitchen'], [0.8, 0.6, 1, 1, 'core']] }]; for (let k = 1; k <= many(10, 3, 6); k++) f.push({ name: `Rooms ${k}01–${k}08`, zones: [[0, 0, 1, 1, 'hotel_rooms']] }); return { W: 28, D: 18, floors: f }; }
    case 'cafe': return { W: 16, D: 12, floors: [{ name: 'Café', zones: [[0, 0, 1, 0.35, 'cafe_bar'], [0, 0.35, 0.75, 1, 'dining', { small: true }], [0.75, 0.35, 1, 1, 'lounge', { open: true }]] }] };
    case 'restaurant': return { W: 20, D: 14, floors: [{ name: 'Dining room & kitchen', zones: [[0, 0, 0.6, 0.38, 'kitchen'], [0.6, 0, 1, 0.38, 'storage'], [0, 0.38, 1, 1, 'dining', { cloth: true }]] }] };
    case 'pub': return { W: 18, D: 12, floors: [{ name: 'Bar room', zones: [[0, 0, 0.75, 0.32, 'bar'], [0.75, 0, 1, 0.32, 'kitchen'], [0, 0.32, 0.7, 1, 'dining'], [0.7, 0.32, 1, 1, 'arcade', { darts: true }]] }, { name: 'Landlord’s flat', zones: [[0, 0, 0.7, 1, 'flat'], [0.7, 0, 1, 1, 'core']] }] };
    case 'shop': case 'store': case 'market': return { W: 22, D: 16, floors: [{ name: 'Shop floor', zones: [[0, 0, 0.8, 1, 'shop', { open: true }], [0.8, 0, 1, 0.6, 'storage'], [0.8, 0.6, 1, 1, 'core']] }, { name: 'Stock room & office', zones: [[0, 0, 0.65, 1, 'storage'], [0.65, 0, 1, 0.6, 'exec'], [0.65, 0.6, 1, 1, 'core']] }] };
    case 'showroom': return { W: 26, D: 18, floors: [{ name: 'Showroom', zones: [[0, 0, 0.7, 1, 'showroom', { open: true }], [0.7, 0, 1, 0.5, 'sales'], [0.7, 0.5, 1, 1, 'garage', { cars: true }]] }] };
    case 'carworks': return { W: 40, D: 24, floors: [{ name: 'Assembly line', zones: [[0, 0, 0.75, 1, 'assembly'], [0.75, 0, 1, 0.5, 'workshop'], [0.75, 0.5, 1, 1, 'core']] }, { name: 'Design & offices', zones: [[0, 0, 0.5, 1, 'open_office', { open: true }], [0.5, 0, 0.8, 0.5, 'exec'], [0.5, 0.5, 0.8, 1, 'meeting'], [0.8, 0, 1, 1, 'core']] }] };
    case 'school': return { W: 30, D: 18, floors: [{ name: 'Infants & hall', zones: [[0, 0, 0.33, 0.55, 'classroom'], [0.33, 0, 0.66, 0.55, 'classroom'], [0.66, 0, 1, 0.55, 'dining', { canteen: true }], [0, 0.55, 0.8, 1, 'hall', { open: true }], [0.8, 0.55, 1, 1, 'core']] }, { name: 'Upper school', zones: [[0, 0, 0.33, 0.55, 'classroom'], [0.33, 0, 0.66, 0.55, 'classroom'], [0.66, 0, 1, 0.55, 'lab'], [0, 0.55, 0.45, 1, 'library'], [0.45, 0.55, 0.8, 1, 'staffroom'], [0.8, 0.55, 1, 1, 'core']] }] };
    case 'university': return { W: 32, D: 20, floors: [{ name: 'Great hall', zones: [[0, 0, 0.6, 1, 'lecture'], [0.6, 0, 1, 0.6, 'library'], [0.6, 0.6, 1, 1, 'core']] }, { name: 'Seminar rooms', zones: [[0, 0, 0.33, 0.55, 'classroom'], [0.33, 0, 0.66, 0.55, 'classroom'], [0.66, 0, 1, 0.55, 'lab'], [0, 0.55, 0.8, 1, 'lounge', { open: true }], [0.8, 0.55, 1, 1, 'core']] }, { name: 'Faculty', zones: [[0, 0, 0.33, 0.5, 'exec'], [0.33, 0, 0.66, 0.5, 'exec'], [0.66, 0, 1, 0.5, 'meeting'], [0, 0.5, 0.8, 1, 'open_office', { open: true }], [0.8, 0.5, 1, 1, 'core']] }] };
    case 'hospital': return { W: 32, D: 20, floors: [{ name: 'Emergency & reception', zones: [[0, 0, 0.4, 1, 'reception', { open: true, nurse: true }], [0.4, 0, 0.8, 1, 'ward', { er: true }], [0.8, 0, 1, 0.5, 'surgery'], [0.8, 0.5, 1, 1, 'core']] }, { name: 'Wards', zones: [[0, 0, 0.42, 1, 'ward'], [0.42, 0, 0.58, 0.5, 'nurses'], [0.42, 0.5, 0.58, 1, 'core'], [0.58, 0, 1, 1, 'ward']] }, { name: 'Surgery & labs', zones: [[0, 0, 0.35, 1, 'surgery'], [0.35, 0, 0.7, 1, 'lab'], [0.7, 0, 1, 0.5, 'exec'], [0.7, 0.5, 1, 1, 'core']] }] };
    case 'rehab': return { W: 22, D: 16, floors: [{ name: 'Day room', zones: [[0, 0, 0.55, 1, 'lounge', { open: true, circle: true }], [0.55, 0, 1, 0.5, 'gym', { small: true }], [0.55, 0.5, 1, 1, 'core']] }, { name: 'Rooms', zones: [[0, 0, 1, 1, 'dorm']] }] };
    case 'lab': case 'tech_lab': return { W: 26, D: 18, floors: [{ name: 'Laboratory', zones: [[0, 0, 0.7, 1, 'lab'], [0.7, 0, 1, 0.5, 'meeting'], [0.7, 0.5, 1, 1, 'core']] }, { name: 'Workshop & offices', zones: [[0, 0, 0.55, 0.6, 'workshop'], [0, 0.6, 0.55, 1, 'open_office', { open: true }], [0.55, 0, 1, 0.6, 'lab'], [0.55, 0.6, 1, 1, 'core']] }] };
    case 'bank': return { W: 26, D: 18, floors: [{ name: 'Banking hall', zones: [[0, 0, 0.7, 1, 'bank_hall'], [0.7, 0, 1, 0.55, 'vault'], [0.7, 0.55, 1, 1, 'core']] }, { name: 'Offices', zones: [[0, 0, 0.55, 1, 'open_office', { open: true }], [0.55, 0, 1, 0.5, 'exec'], [0.55, 0.5, 0.8, 1, 'meeting'], [0.8, 0.5, 1, 1, 'core']] }] };
    case 'exchange': return { W: 30, D: 20, floors: [{ name: 'Trading floor', zones: [[0, 0, 0.8, 1, 'trading'], [0.8, 0, 1, 0.5, 'reception'], [0.8, 0.5, 1, 1, 'core']] }, { name: 'Listings & offices', zones: [[0, 0, 0.5, 1, 'open_office', { open: true }], [0.5, 0, 0.8, 0.5, 'meeting', { big: true }], [0.5, 0.5, 0.8, 1, 'exec'], [0.8, 0, 1, 1, 'core']] }] };
    case 'town_hall': case 'palace': return { W: 32, D: 22, floors: [{ name: role === 'palace' ? 'State rooms' : 'Lobby & services', zones: [[0, 0, 0.55, 1, role === 'palace' ? 'gallery' : 'reception', { open: true }], [0.55, 0, 1, 0.6, role === 'palace' ? 'dining_room' : 'open_office', { open: true }], [0.55, 0.6, 1, 1, 'core']] }, { name: role === 'palace' ? 'Throne room' : 'Council chamber', zones: [[0, 0, 0.7, 1, 'council'], [0.7, 0, 1, 0.5, 'exec'], [0.7, 0.5, 1, 1, 'core']] }, { name: role === 'palace' ? 'Royal apartments' : "Mayor's office", zones: [[0, 0, 0.4, 0.6, 'exec', { mayor: true }], [0.4, 0, 0.75, 0.6, 'meeting', { big: true }], [0, 0.6, 0.75, 1, 'library'], [0.75, 0, 1, 1, 'core']] }] };
    case 'court': return { W: 28, D: 20, floors: [{ name: 'Courtroom', zones: [[0, 0, 0.7, 1, 'courtroom'], [0.7, 0, 1, 0.5, 'exec'], [0.7, 0.5, 1, 1, 'core']] }, { name: 'Chambers', zones: [[0, 0, 0.5, 0.5, 'exec'], [0.5, 0, 1, 0.5, 'library'], [0, 0.5, 0.8, 1, 'meeting', { big: true }], [0.8, 0.5, 1, 1, 'core']] }] };
    case 'police': return { W: 26, D: 18, floors: [{ name: 'Front desk & cells', zones: [[0, 0, 0.5, 1, 'reception', { open: true }], [0.5, 0, 1, 0.55, 'cells'], [0.5, 0.55, 0.8, 1, 'meeting', { interview: true }], [0.8, 0.55, 1, 1, 'core']] }, { name: 'Detectives', zones: [[0, 0, 0.65, 1, 'open_office', { open: true }], [0.65, 0, 1, 0.5, 'exec'], [0.65, 0.5, 1, 1, 'core']] }] };
    case 'jail': return { W: 28, D: 20, floors: [{ name: 'Cell block A', zones: [[0, 0, 1, 0.55, 'cells'], [0, 0.55, 0.65, 1, 'dining', { canteen: true }], [0.65, 0.55, 1, 1, 'core']] }, { name: 'Cell block B & yard', zones: [[0, 0, 1, 0.55, 'cells'], [0, 0.55, 0.65, 1, 'gym'], [0.65, 0.55, 1, 1, 'core']] }] };
    case 'chapel': return { W: 18, D: 28, floors: [{ name: 'Nave', zones: [[0, 0, 1, 1, 'chapel']] }] };
    case 'fire': return { W: 26, D: 18, floors: [{ name: 'Engine bay', zones: [[0, 0, 0.7, 1, 'garage', { fire: true }], [0.7, 0, 1, 0.55, 'workshop'], [0.7, 0.55, 1, 1, 'core']] }, { name: 'Crew quarters', zones: [[0, 0, 0.5, 1, 'dorm'], [0.5, 0, 0.8, 0.6, 'dining', { small: true }], [0.5, 0.6, 0.8, 1, 'lounge'], [0.8, 0, 1, 1, 'core']] }] };
    case 'depot': return { W: 34, D: 22, floors: [{ name: 'Bus garage', zones: [[0, 0, 0.75, 1, 'garage'], [0.75, 0, 1, 0.5, 'workshop'], [0.75, 0.5, 1, 1, 'lounge']] }] };
    case 'metro': return { W: 30, D: 20, levels: ['−1', 'G'], floors: [{ name: 'Platforms · underground', zones: [[0, 0, 1, 1, 'platforms']] }, { name: 'Ticket hall · street level', zones: [[0, 0, 1, 0.55, 'concourse'], [0, 0.55, 0.4, 1, 'cafe_bar'], [0.4, 0.55, 0.7, 1, 'shop', { small: true }], [0.7, 0.55, 1, 1, 'escalators']] }] };
    case 'railway': return { W: 30, D: 20, floors: [{ name: role === 'metro' ? 'Ticket hall' : 'Concourse', zones: [[0, 0, 1, 0.55, 'concourse'], [0, 0.55, 0.4, 1, 'cafe_bar'], [0.4, 0.55, 0.7, 1, 'shop', { small: true }], [0.7, 0.55, 1, 1, 'lounge', { open: true }]] }] };
    case 'airport': return { W: 40, D: 24, floors: [{ name: 'Check-in', zones: [[0, 0, 1, 0.45, 'checkin'], [0, 0.45, 0.4, 1, 'shop', { small: true }], [0.4, 0.45, 0.7, 1, 'cafe_bar'], [0.7, 0.45, 1, 1, 'core']] }, { name: 'Departure gates', zones: [[0, 0, 1, 0.6, 'gates'], [0, 0.6, 0.4, 1, 'dining'], [0.4, 0.6, 0.7, 1, 'shop', { small: true }], [0.7, 0.6, 1, 1, 'core']] }] };
    case 'power': return { W: 34, D: 22, floors: [{ name: 'Turbine hall', zones: [[0, 0, 0.72, 1, 'turbines'], [0.72, 0, 1, 0.5, 'control'], [0.72, 0.5, 1, 1, 'workshop']] }] };
    case 'water': case 'sewer': return { W: 30, D: 20, floors: [{ name: role === 'water' ? 'Pump house' : 'Treatment hall', zones: [[0, 0, 0.7, 1, 'tanks', { dirty: role === 'sewer' }], [0.7, 0, 1, 0.5, 'control'], [0.7, 0.5, 1, 1, 'lab']] }] };
    case 'waste': return { W: 30, D: 20, floors: [{ name: 'Sorting hall', zones: [[0, 0, 0.65, 1, 'sorting'], [0.65, 0, 1, 0.5, 'garage', { small: true }], [0.65, 0.5, 1, 1, 'lounge']] }] };
    case 'sports': return { W: 36, D: 26, floors: [{ name: 'Gym & courts', zones: [[0, 0, 0.6, 0.72, 'court_floor'], [0, 0.72, 0.6, 1, 'stands'], [0.6, 0, 1, 0.6, 'gym'], [0.6, 0.6, 1, 1, 'lockers']] }] };
    case 'museum': return { W: 30, D: 20, floors: [{ name: 'Main gallery', zones: [[0, 0, 0.75, 1, 'gallery'], [0.75, 0, 1, 0.5, 'reception'], [0.75, 0.5, 1, 1, 'core']] }, { name: 'Upper gallery', zones: [[0, 0, 0.75, 1, 'gallery'], [0.75, 0, 1, 0.5, 'cafe_bar'], [0.75, 0.5, 1, 1, 'core']] }] };
    case 'attraction': return { W: 24, D: 18, floors: [{ name: 'Hall of games', zones: [[0, 0, 0.7, 1, 'arcade'], [0.7, 0, 1, 0.5, 'cafe_bar'], [0.7, 0.5, 1, 1, 'lounge', { open: true }]] }] };
    case 'baths': return { W: 26, D: 18, floors: [{ name: 'Thermal pools', zones: [[0, 0, 0.7, 1, 'pools'], [0.7, 0, 1, 0.5, 'lockers'], [0.7, 0.5, 1, 1, 'cafe_bar']] }] };
    case 'cruise': return { W: 12, D: 34, floors: [{ name: 'Main deck', zones: [[0, 0, 1, 0.3, 'bar'], [0, 0.3, 1, 1, 'dining']], deck: true }] };
    case 'hut': case 'ski': case 'cablecar': return { W: 16, D: 12, floors: [{ name: 'Lodge', zones: [[0, 0, 0.6, 1, 'lodge'], [0.6, 0, 1, 0.5, 'cafe_bar'], [0.6, 0.5, 1, 1, 'dorm', { small: true }]] }] };
    case 'park': return { W: 30, D: 22, outdoor: true, floors: [{ name: 'The park', zones: [[0, 0, 1, 1, 'park']] }] };
    case 'cemetery': return { W: 28, D: 22, outdoor: true, floors: [{ name: 'The graves', zones: [[0, 0, 1, 1, 'cemetery']] }] };
    case 'construction': return { W: 24, D: 16, outdoor: true, floors: [{ name: 'Building site', zones: [[0, 0, 1, 1, 'site']] }] };
    default: return { W: 22, D: 16, floors: [{ name: 'Ground floor', zones: [[0, 0, 0.6, 1, 'open_office', { open: true }], [0.6, 0, 1, 0.5, 'meeting'], [0.6, 0.5, 1, 1, 'lounge', { open: true }]] }] };
  }
}

// ---------- filling a zone ----------
const grid = (a0, a1, step, pad = 0) => { const out = [], n = Math.max(1, Math.floor((a1 - a0 - 2 * pad) / step)); const s = (a1 - a0 - 2 * pad) / n; for (let k = 0; k < n; k++) out.push(a0 + pad + s * (k + 0.5)); return out; };
const PI = Math.PI;

function fillZone(g, kind, x0, z0, x1, z1, o, i, H) {
  const w = x1 - x0, d = z1 - z0, cx = (x0 + x1) / 2, cz = (z0 + z1) / 2, S = [];
  const add = r => { if (Array.isArray(r)) S.push(...r); else if (r) S.push(r); };
  const roam = (n = 4) => { for (let k = 0; k < n; k++) S.push({ x: x0 + 0.8 + ((k * 0.618) % 1) * (w - 1.6), z: z0 + 0.8 + ((k * 0.381 + 0.2) % 1) * (d - 1.6), rot: k * 1.3, pose: 'stand', use: 'roam', y: 0 }); };
  switch (kind) {
    case 'open_office': {
      for (const zz of grid(z0, z1, 3.4, 0.3)) for (const xx of grid(x0, x1, 1.6, 0.4)) { add(F.workstation(g, xx, zz - 1.25, 0, i++)); add(F.workstation(g, xx, zz + 1.25, PI, i++)); }
      F.plant(g, x0 + 0.5, z0 + 0.5); F.printer(g, x1 - 0.6, z1 - 0.6, PI); F.waterCooler(g, x0 + 0.5, z1 - 0.5); roam(3); break;
    }
    case 'exec': {
      F.rug(g, cx, cz, w * 0.7, d * 0.6, o.mayor ? 0x7a2a2a : 0x6a5a4a); add(F.execDesk(g, cx, z0 + 1.2, 0));
      F.bookshelf(g, cx, z0 + 0.25, 0, Math.min(2.6, w - 1)); if (d > 4.5) { add(F.sofa(g, x0 + 1.3, z1 - 0.8, PI, i, 2)); F.coffeeTable(g, x0 + 1.3, z1 - 1.8); }
      F.plant(g, x1 - 0.5, z1 - 0.5); F.painting(g, x1 - 0.06, 1.3, cz, -PI / 2, 1.2, 0.9, i); if (o.mayor) for (const sx of [-1, 1]) { F.cyl(g, 0.03, 2.2, cx + sx * 1.6, 0, z0 + 0.6, 0xd8b04a); F.box(g, 0.6, 0.4, 0.02, cx + sx * 1.6 + 0.3, 1.7, z0 + 0.6, sx < 0 ? 0x2e8a57 : 0xd23a2a); }
      break;
    }
    case 'meeting': {
      const n = Math.max(2, Math.min(o.big ? 6 : 4, Math.floor((Math.max(w, d) - 2.5) / 0.8)));
      add(F.meetingTable(g, cx, cz, w > d ? PI / 2 : 0, n, o.interview ? 0x777777 : 0x5a3a26));
      if (w > d) F.tv(g, x1 - 0.3, cz, -PI / 2, 1.6); else F.whiteboard(g, cx, z0 + 0.06, 0, Math.min(2.4, w - 1));
      F.plant(g, x0 + 0.5, z0 + 0.5, false); break;
    }
    case 'reception': {
      add(F.counter(g, cx, z0 + 0.6, 0, Math.min(4, w - 2), o.nurse ? 'nurse' : 'reception', i));
      for (const xx of grid(x0, x1, 3.2, 0.5)) if (d > 6) add(F.sofa(g, xx, z1 - 1.0, PI, i++, 2));
      F.plant(g, x0 + 0.6, z0 + 0.6); F.plant(g, x1 - 0.6, z0 + 0.6); if (d > 7) { F.rug(g, cx, cz + 1, w * 0.6, d * 0.4, 0x8a3a3a); F.coffeeTable(g, cx, z1 - 2.4); }
      roam(4); break;
    }
    case 'lounge': case 'hall': case 'staffroom': {
      if (o.circle) { for (let k = 0; k < 8; k++) { const a = k * PI / 4, r = Math.min(w, d) * 0.3; add(F.chair(g, cx + Math.sin(a) * r, cz + Math.cos(a) * r, a + PI, 0x6a5a4a, false)); } F.rug(g, cx, cz, r2(w, d), r2(w, d), 0x6a7a5a); break; }
      if (kind === 'hall') { F.rug(g, cx, cz, w * 0.8, d * 0.6, 0xa89878); roam(8); F.plant(g, x0 + 0.5, z0 + 0.5); break; }
      F.rug(g, cx, cz, w * 0.7, d * 0.6, 0x5a6a7a); add(F.sofa(g, cx, z0 + 1.0, 0, i, 3)); if (d > 4) add(F.sofa(g, cx, z1 - 1.0, PI, i + 1, 3)); F.coffeeTable(g, cx, cz);
      F.plant(g, x0 + 0.5, z1 - 0.5); F.waterCooler(g, x1 - 0.5, z0 + 0.5); if (kind === 'staffroom') F.kitchenette(g, x1 - 1.6, z1 - 0.1, PI, i); roam(3); break;
    }
    case 'cafe_bar': add(F.counter(g, cx, z0 + 0.95, 0, Math.min(5, w - 1.5), 'cafe', i)); roam(2); break;
    case 'bar': add(F.counter(g, cx, z0 + 0.95, 0, Math.min(7, w - 1.5), 'bar', i)); roam(3); break;
    case 'kitchen': add(F.kitchen(g, x0 + 0.1, z0 + 0.1, x1 - 0.1, z1 - 0.1, i)); break;
    case 'dining': {
      for (const zz of grid(z0, z1, 2.4, 0.3)) for (const xx of grid(x0, x1, 2.4, 0.3)) add(F.diningTable(g, xx, zz, 0, i++, o.cloth ? 0xf4f0e6 : null));
      if (!o.canteen) F.plant(g, x1 - 0.5, z1 - 0.5); else F.counter(g, cx, z0 + 0.1, 0, Math.min(5, w - 2), 'checkout', i); break;
    }
    case 'dining_room': add(F.meetingTable(g, cx, cz, w > d ? PI / 2 : 0, 4, 0x4a2e1e)); F.rug(g, cx, cz, w * 0.8, d * 0.7, 0x7a2a2a); F.painting(g, cx, 1.4, z0 + 0.05, 0, 1.6, 1.1, i); break;
    case 'living': F.rug(g, cx, cz, w * 0.7, d * 0.6, 0x7a5a4a); add(F.sofa(g, cx, z1 - 1.2, PI, i, 3)); F.tv(g, cx, z0 + 0.4, 0, 1.6); F.coffeeTable(g, cx, cz + 0.4); F.plant(g, x0 + 0.5, z0 + 0.5); F.bookshelf(g, x0 + 0.2, cz, PI / 2, 2); break;
    case 'library': for (const xx of grid(x0, x1, 2.0, 0.2)) F.bookshelf(g, xx, z0 + 0.2, 0, 1.8); for (const xx of grid(x0, x1, 2.6, 0.6)) if (d > 4) add(F.meetingTable(g, xx, cz + 0.8, 0, 2, 0x6e4a32)); break;
    case 'bedroom': add(F.bed(g, cx, z0 + 1.15, 0, i, !!o.double)); F.wardrobe(g, x1 - 0.7, z1 - 0.3, PI, i); F.rug(g, cx, cz + 0.5, 1.8, 1.2, 0x8a7a6a); break;
    case 'bath': F.bathroom(g, x0 + 0.1, z0 + 0.1, x1 - 0.1, z1 - 0.1); break;
    case 'flat': {
      // A flat: living room with sofa, TV and a table at the front, kitchenette, a bedroom and a bathroom at the back.
      const mid = z0 + d * 0.55;
      F.rug(g, cx, z0 + d * 0.28, w * 0.6, d * 0.3, [0x7a5a4a, 0x4a5a7a, 0x6a7a4a][i % 3]);
      add(F.sofa(g, x0 + w * 0.35, z0 + d * 0.42, PI, i, 3)); F.tv(g, x0 + w * 0.35, z0 + 0.35, 0, 1.3); F.coffeeTable(g, x0 + w * 0.35, z0 + d * 0.27);
      add(F.kitchenette(g, x1 - 1.5, z0 + 0.1, 0, i)); add(F.diningTable(g, x1 - 1.6, z0 + d * 0.33, 0, i));
      add(F.bed(g, x0 + 1.2, z1 - 1.25, PI, i, true)); F.wardrobe(g, x0 + 2.8, z1 - 0.35, PI, i);
      if (w > 7) add(F.bed(g, x0 + w * 0.6, z1 - 1.25, PI, i + 1));
      F.bathroom(g, x1 - 2.2, mid + 0.2, x1 - 0.15, z1 - 0.15); F.plant(g, x0 + 0.4, z0 + 0.4, false);
      wall(g, x0, mid, x1, mid, H, 1.0, true); wall(g, x1 - 2.4, mid, x1 - 2.4, z1, H, 0, true);
      break;
    }
    case 'hotel_rooms': {
      const n = Math.max(2, Math.floor(w / 5)), rw = w / n;
      for (let k = 0; k < n; k++) for (const side of [-1, 1]) {
        const rx = x0 + rw * (k + 0.5), rz = side < 0 ? z0 + d * 0.22 : z1 - d * 0.22, rot = side < 0 ? 0 : PI;
        add(F.bed(g, rx, side < 0 ? z0 + 1.2 : z1 - 1.2, rot, i++, true)); F.tv(g, rx + rw * 0.3, side < 0 ? z0 + d * 0.38 : z1 - d * 0.38, rot + PI, 1.0);
        add(F.chair(g, rx - rw * 0.32, rz, rot + PI / 2, 0x7a3b3b, false)); F.bathroom(g, rx + rw * 0.2, side < 0 ? z0 + 0.1 : z1 - 2.2, rx + rw * 0.48, side < 0 ? z0 + 2.2 : z1 - 0.1);
        wall(g, x0 + rw * (k + 1), side < 0 ? z0 : z1 - d * 0.42, x0 + rw * (k + 1), side < 0 ? z0 + d * 0.42 : z1, H, 0, true);
      }
      wall(g, x0, z0 + d * 0.42, x1, z0 + d * 0.42, H, 1.1, true, n); wall(g, x0, z1 - d * 0.42, x1, z1 - d * 0.42, H, 1.1, true, n);
      F.rug(g, cx, cz, w - 1, d * 0.12, 0x7a2a2a); roam(3); break;
    }
    case 'shop': {
      if (o.pharmacy) { add(F.counter(g, cx, z0 + 0.4, 0, Math.min(4, w - 2), 'checkout', i)); for (const xx of grid(x0, x1, 1.6, 0.2)) F.bookshelf(g, xx, z0 + 0.15, 0, 1.4); roam(4); break; }
      const rows = grid(x0, x1, 2.6, 0.6).slice(0, o.small ? 2 : 99);
      for (const xx of rows) add(F.shelfRow(g, xx, z0 + d * 0.42, 0, Math.min(6, d * 0.55), i++));
      if (!o.small) F.fridgeWall(g, x0 + 0.5, x1 - 0.5, z0 + 0.4);
      for (const xx of grid(x0, x1, 3.2, 1).slice(0, o.small ? 1 : 3)) add(F.counter(g, xx, z1 - 2.2, 0, 1.6, 'checkout', i++));
      break;
    }
    case 'storage': case 'packing': {
      for (const xx of grid(x0, x1, 1.6, 0.3)) { F.box(g, 1.2, 2.4, 0.6, xx, 0, z0 + 0.4, 0x5a6a7a, { metal: 0.4 }); for (let r = 0; r < 4; r++) for (let k = 0; k < 2; k++) F.box(g, 0.5, 0.4, 0.5, xx - 0.3 + k * 0.6, 0.05 + r * 0.6, z0 + 0.4, [0xb08050, 0xa07040, 0xc09060][(r + k + i) % 3]); }
      if (kind === 'packing') { for (const xx of grid(x0, x1, 2.6, 0.6)) add(F.workbench(g, xx, cz, 0, i++)); }
      else { F.box(g, 1.2, 0.15, 1.0, cx, 0, cz + 0.5, 0x9c6b45); for (let k = 0; k < 3; k++) F.box(g, 0.5, 0.45, 0.45, cx - 0.3 + (k % 2) * 0.6, 0.15 + Math.floor(k / 2) * 0.45, cz + 0.5, 0xb08050); roam(2); }
      break;
    }
    case 'workshop': { for (const zz of grid(z0, z1, 3.4, 0.2)) for (const xx of grid(x0, x1, 2.6, 0.3)) add((Math.round(xx + zz) % 2 ? F.machine : F.workbench)(g, xx, zz - 1.0, 0, i++, 0x4a6a8a)); break; }
    case 'press': { for (const zz of grid(z0, z1, 3.4, 0.2)) for (const xx of grid(x0, x1, 2.8, 0.3)) add(F.machine(g, xx, zz - 1.0, 0, i++, 0x2a4a3a)); F.conveyor(g, x0 + 0.5, x1 - 0.5, z1 - 0.7); break; }
    case 'assembly': {
      F.conveyor(g, x0 + 1, x1 - 1, cz); const cars = Math.floor((w - 2) / 5.5);
      for (let k = 0; k < cars; k++) { const xx = x0 + 3 + k * 5.5; if (o.bikes) { F.box(g, 0.1, 0.5, 1.6, xx, 0.85, cz, 0xd23a2a); for (const zz of [-0.6, 0.6]) { const w2 = F.cyl(g, 0.35, 0.05, xx, 1.1, cz + zz, 0x222222); w2.rotation.x = PI / 2; } }
        else F.carBody(g, xx, cz, PI / 2, [0xd23a2a, 0x2e6da4, 0xe8e8e8, 0x2a2a2a, 0x3c9646][k % 5], k / Math.max(1, cars - 1));
        F.robotArm(g, xx - 1.5, cz - 1.7); add({ x: xx, z: cz + 1.4, rot: PI, pose: 'serve', use: 'work', y: 0 }); add({ x: xx + 1.2, z: cz - 1.5, rot: 0, pose: 'serve', use: 'work', y: 0 }); }
      F.box(g, w - 1, 0.02, 0.12, cx, 0.026, cz - 2.6, 0xe8c040, { noShadow: true }); F.box(g, w - 1, 0.02, 0.12, cx, 0.026, cz + 2.6, 0xe8c040, { noShadow: true });
      break;
    }
    case 'showroom': { let k = 0; for (const zz of grid(z0, z1, 5.5, 0.5)) for (const xx of grid(x0, x1, 4.5, 0.5)) { F.box(g, 3, 0.15, 5, xx, 0, zz, 0xd8d8d8, { metal: 0.3, rough: 0.2 }); F.carBody(g, xx, zz, (k % 2 ? 0.3 : -0.3), [0xd23a2a, 0x2e6da4, 0xe8e8e8, 0x2a2a2a, 0xe8c040][k++ % 5], 1); add({ x: xx + 1.7, z: zz + 1.5, rot: -PI / 2, pose: 'stand', use: 'shop', y: 0 }); } break; }
    case 'sales': for (const zz of grid(z0, z1, 2.8, 0.3)) add(F.execDesk(g, cx, zz - 1, 0)); break;
    case 'garage': {
      const n = Math.max(1, Math.floor(w / 4)), fire = !!o.fire;
      for (let k = 0; k < n; k++) { const xx = x0 + 2 + k * (w - 4) / Math.max(1, n - 1 || 1); if (o.cars || o.small) F.carBody(g, xx, cz, 0, [0xd8d8d8, 0x2e6da4][k % 2], 1); else add(F.bus(g, xx, cz, 0, fire ? 0xc8282a : 0xe8c040, fire)); }
      F.lockers(g, cx, z0 + 0.3, 0, Math.min(12, Math.floor(w / 0.5) - 2)); for (let xx = x0 + 1; xx < x1; xx += 4) F.box(g, 0.12, 0.02, d - 2, xx - 2, 0.026, cz, 0xe8e8e8, { noShadow: true }); roam(3); break;
    }
    case 'classroom': {
      F.whiteboard(g, cx, z0 + 0.06, 0, Math.min(3, w - 1)); add(F.workstation(g, x0 + 1.2, z0 + 1.0, 0, i));
      S[S.length - 1].use = 'teach'; S[S.length - 1].pose = 'talk'; S[S.length - 1].z = z0 + 1.6; S[S.length - 1].x = cx; S[S.length - 1].y = 0; S[S.length - 1].rot = 0;
      for (const zz of grid(z0 + 2.4, z1, 1.3, 0.1)) for (const xx of grid(x0, x1, 1.1, 0.4)) add(F.classDesk(g, xx, zz + 0.45, PI, i++));
      F.bookshelf(g, x1 - 0.2, z1 - 1.2, -PI / 2, 1.6); break;
    }
    case 'lecture': {
      F.whiteboard(g, cx, z0 + 0.06, 0, Math.min(5, w - 1)); add(F.podium(g, cx, z0 + 1.0, 0)); S[S.length - 1].z = z0 + 1.2;
      for (const zz of grid(z0 + 3, z1, 1.3, 0.2)) { F.box(g, w - 1.2, 0.04, 0.35, cx, 0.72, zz - 0.35, 0x8a6a4a); for (const xx of grid(x0, x1, 0.75, 0.6)) { add(F.chair(g, xx, zz + 0.2, PI, 0x5a2a2a, false)); S[S.length - 1].use = 'class'; S[S.length - 1].pose = 'write'; } } break;
    }
    case 'ward': { for (const xx of grid(x0, x1, 2.6, 0.3)) { add(F.bed(g, xx, z0 + 1.2, 0, i++, false, true)); if (d > 5.5) add(F.bed(g, xx, z1 - 1.2, PI, i++, false, true)); } F.box(g, 0.12, 0.02, d - 1, x0 + 0.1, 0.026, cz, 0x5ac8a0, { noShadow: true }); roam(2); break; }
    case 'nurses': add(F.counter(g, cx, z0 + 0.6, 0, Math.min(3, w - 1), 'nurse', i)); F.lockers(g, cx, z1 - 0.4, PI, 4); break;
    case 'surgery': {
      F.box(g, 0.8, 0.9, 2.0, cx, 0, cz, 0x6a8aa8, { metal: 0.5 }); F.box(g, 0.75, 0.1, 1.9, cx, 0.9, cz, 0x7ac8d8); add({ x: cx, z: cz, rot: 0, pose: 'lie', use: 'patient', y: 1.02 });
      for (const sx of [-0.8, 0.8]) F.ball(g, 0.35, cx + sx * 0.4, 2.6, cz + sx * 0.3, 0xf8f8f0, { basic: true });
      add([{ x: cx - 0.9, z: cz, rot: PI / 2, pose: 'serve', use: 'work', y: 0 }, { x: cx + 0.9, z: cz - 0.4, rot: -PI / 2, pose: 'serve', use: 'work', y: 0 }, { x: cx + 0.9, z: cz + 0.6, rot: -PI / 2, pose: 'serve', use: 'work', y: 0 }]);
      F.box(g, 0.5, 1.4, 0.5, x1 - 0.5, 0, z0 + 0.5, 0xd8d8d8); F.box(g, 0.45, 0.35, 0.05, x1 - 0.5, 1.5, z0 + 0.8, 0x15171b); F.box(g, 0.4, 0.3, 0.01, x1 - 0.5, 1.52, z0 + 0.83, 0x2ad58a, { glow: 0.7 }); break;
    }
    case 'lab': { for (const zz of grid(z0, z1, 3.0, 0.2)) for (const xx of grid(x0, x1, 2.8, 0.3)) add(F.labBench(g, xx, zz - 0.9, 0, i++)); if (w > 4) add(F.fumeHood(g, x1 - 1.0, z1 - 0.1, PI)); break; }
    case 'trading': {
      F.tickerWall(g, cx, z0 + 0.1, 0, Math.min(16, w - 1));
      for (const zz of grid(z0 + 2.2, z1, 2.9, 0.2)) for (const xx of grid(x0, x1, 2.0, 0.5)) add(F.tradingDesk(g, xx, zz - 0.4, PI, i++));
      F.box(g, 3, 1.1, 1.0, cx, 0, z0 + 2.0, 0xd8b04a, { metal: 0.5 }); F.cyl(g, 0.1, 0.25, cx, 1.1, z0 + 2.0, 0xd8b04a, { metal: 0.8 }); break;   // the bell podium
    }
    case 'bank_hall': {
      add(F.counter(g, cx, z0 + 0.4, 0, Math.min(8, w - 2), 'bank', i)); for (const xx of grid(x0, x1, 3.4, 1)) add(F.bench(g, xx, z1 - 1.0, PI, 2.4, 0));
      for (let k = 0; k < 6; k++) F.cyl(g, 0.03, 0.95, cx - 2.5 + k, 0, z0 + 3.0, 0xd8b04a, { metal: 0.8 }); F.box(g, 5, 0.06, 0.04, cx, 0.9, z0 + 3.0, 0x8a1a2a);
      F.rug(g, cx, cz + 1, w * 0.7, d * 0.4, 0x2a4a3a); F.plant(g, x0 + 0.6, z1 - 0.6); F.plant(g, x1 - 0.6, z1 - 0.6); roam(4); break;
    }
    case 'vault': F.vault(g, cx, z0 + 0.3, 0); F.safeBoxes(g, x0 + 0.3, cz + 0.5, PI / 2, Math.min(3, d - 2)); F.safeBoxes(g, x1 - 0.3, cz + 0.5, -PI / 2, Math.min(3, d - 2)); add({ x: cx, z: z1 - 1.0, rot: PI, pose: 'stand', use: 'work', y: 0 }); break;
    case 'courtroom': {
      add(F.judgeBench(g, cx, z0 + 1.2, 0)); add(F.chair(g, cx + 2.6, z0 + 2.4, -PI / 2 - 0.5, 0x5a3a26, false));
      for (const sx of [-1, 1]) { add(F.meetingTable(g, cx + sx * 2.2, z0 + 4.4, PI / 2, 2, 0x6e4a32)); }
      for (let k = 0; k < 2; k++) add(F.pew(g, x0 + 1.0, z0 + 2.0 + k * 1.0, PI / 2, 3.0));   // jury box
      for (const zz of grid(z0 + 6, z1, 1.1, 0.2)) add(F.pew(g, cx, zz, PI, Math.min(8, w - 2)));
      for (const s of S) if (s.use === 'pray') { s.use = 'wait'; s.pose = 'sit'; } break;
    }
    case 'council': {
      add(F.podium(g, cx, z0 + 0.6, 0)); F.box(g, 4, 0.3, 2, cx, 0, z0 + 0.6, 0x7a2a2a);
      for (let r = 0; r < 3; r++) { const R = 4 + r * 1.4; for (let k = 0; k < 7 + r * 2; k++) { const a = -1.1 + k * 2.2 / (6 + r * 2); add(F.chair(g, cx + Math.sin(a) * R, z0 + 0.8 + Math.cos(a) * R, a + PI, 0x7a2a2a, false)); S[S.length - 1].use = 'meet'; } }
      for (const sx of [-1, 1]) { F.cyl(g, 0.04, 3, cx + sx * 3, 0, z0 + 0.3, 0xd8b04a); F.box(g, 1.0, 0.7, 0.02, cx + sx * 3 + 0.5, 2.2, z0 + 0.3, sx < 0 ? 0x2e8a57 : 0xd23a2a); } break;
    }
    case 'cells': { const n = Math.max(2, Math.floor(w / 3)); for (let k = 0; k < n; k++) { const a = x0 + k * w / n; add(F.cell(g, a + 0.1, z0 + 0.1, a + w / n - 0.1, z0 + d * 0.65, k)); wall(g, a + w / n, z0, a + w / n, z0 + d * 0.65, H, 0, true); } add(F.counter(g, cx, z1 - 1.2, PI, 2, 'reception', i)); break; }
    case 'chapel': {
      add(F.altar(g, cx, z0 + 1.6, 0)); for (const zz of grid(z0 + 4, z1 - 1, 1.15, 0)) for (const sx of [-1, 1]) add(F.pew(g, cx + sx * (w / 4 + 0.3), zz, PI, w / 2 - 1.8));
      F.rug(g, cx, cz + 2, 1.2, d - 4, 0x8a1a2a); for (const sx of [-1, 1]) for (const zz of grid(z0, z1, 5)) { F.box(g, 0.05, 3.2, 1.6, cx + sx * (w / 2 - 0.08), 0.8, zz, [0x3a6ad5, 0xd53a6a, 0xd5a02a, 0x2ad58a][Math.round(zz) & 3], { glow: 0.5, opacity: 0.85 }); } break;
    }
    case 'dorm': { for (const xx of grid(x0, x1, 1.6, 0.3)) { add(F.bunk(g, xx, z0 + 1.2, 0, i++)); if (d > 5 && !o.small) add(F.bunk(g, xx, z1 - 1.2, PI, i++)); } F.lockers(g, cx, cz, 0, 4); break; }
    case 'gym': { for (const xx of grid(x0, x1, 1.2, 0.3)) add(F.treadmill(g, xx, z0 + 1.2, 0, i++)); for (const xx of grid(x0, x1, 3.0, 0.4)) if (d > 5) add(F.weights(g, xx, z1 - 1.6, PI)); F.rug(g, cx, cz + 0.6, w * 0.6, 1.5, 0x3a5a8a); break; }
    case 'stands': { let r = 0; for (const zz of grid(z0, z1, 0.9, 0.1)) { F.box(g, w - 0.6, 0.35 * (r + 1), 0.9, cx, 0, zz, 0x8a8a94); for (const xx of grid(x0, x1, 0.6, 0.4)) { F.box(g, 0.45, 0.06, 0.4, xx, 0.35 * (r + 1), zz, [0xd23a2a, 0x3c64b4, 0xe8c040][r % 3]); S.push({ x: xx, z: zz + 0.05, rot: PI, pose: 'sit', use: 'wait', y: 0.35 * (r + 1) + 0.05 }); } r++; } break; }
    case 'lockers': F.lockers(g, cx, z0 + 0.3, 0, Math.floor(w / 0.5) - 1); add(F.bench(g, cx, cz, 0, Math.min(4, w - 1))); F.bathroom(g, x0 + 0.2, z1 - 2.2, x0 + 2.5, z1 - 0.2); break;
    case 'court_floor': { F.box(g, w - 1, 0.02, d - 1, cx, 0.026, cz, 0xc8884a, { rough: 0.3, noShadow: true }); for (const zz of [z0 + 0.8, z1 - 0.8]) { F.cyl(g, 0.06, 3.0, cx, 0, zz, 0x777777); F.box(g, 1.2, 0.8, 0.05, cx, 3.0, zz, 0xffffff); F.cyl(g, 0.3, 0.03, cx, 2.9, zz + (zz < cz ? 0.35 : -0.35), 0xd25a2a); } F.ball(g, 0.12, cx + 1, 0.12, cz, 0xd2702a); for (let k = 0; k < 6; k++) S.push({ x: cx + (k % 3 - 1) * 2.5, z: cz + (k < 3 ? -2 : 2), rot: k < 3 ? 0 : PI, pose: 'run', use: 'exercise', y: 0 }); break; }
    case 'pools': { F.box(g, w - 2, 0.4, d - 3, cx, 0, cz, 0xd8e8e8); F.box(g, w - 2.6, 0.02, d - 3.6, cx, 0.4, cz, 0x5ab8d8, { opacity: 0.8, rough: 0.05 }); for (let k = 0; k < 8; k++) S.push({ x: x0 + 2 + (k % 4) * (w - 4) / 3, z: cz + (k < 4 ? -1 : 1.2), rot: k * 0.8, pose: 'bathe', use: 'rest', y: 0.05 }); add(F.bench(g, cx, z1 - 0.6, PI, w - 3)); break; }
    case 'concourse': case 'checkin': {
      F.board(g, cx, z0 + 0.1, 0, Math.min(6, w - 2), 0x0a0d12, 5);
      for (const xx of grid(x0, x1, 4.2, 0.5).slice(0, kind === 'checkin' ? 6 : 2)) add(F.counter(g, xx, z0 + 0.7, 0, 2.2, 'ticket', i++));
      if (kind === 'concourse') for (const xx of grid(x0, x1, 3.6, 1)) add(F.bench(g, xx, z1 - 1.0, PI, 2.6, 2));
      else for (const xx of grid(x0, x1, 3.0, 1)) for (let k = 0; k < 3; k++) F.box(g, 0.45, 0.65, 0.3, xx - 0.6 + k * 0.6, 0, z0 + 3.6 + k * 0.2, [0x2a2a2a, 0x3c64b4, 0xd23a2a][k]);
      roam(8); break;
    }
    case 'gates': {
      for (const sx of grid(x0, x1, 9, 1)) { add(F.counter(g, sx, z0 + 0.4, 0, 2, 'ticket', i++)); F.board(g, sx, z0 + 0.1, 0, 2, 0x0a0d12, 2); }
      for (const zz of grid(z0 + 2.6, z1, 1.6, 0.2)) for (const xx of grid(x0, x1, 3.2, 0.6)) add(F.bench(g, xx, zz, PI, 2.6, 1));
      F.box(g, w, 2.6, 0.06, cx, 0.2, z0 + 0.03, 0x9ad0f0, { opacity: 0.35 }); roam(4); break;
    }
    case 'platforms': {   // an island platform between two tracks, a train standing at one of them
      const pw = Math.min(7, w * 0.36), lc = [0xf2c230, 0xd23a2a, 0x2e6da4];
      F.box(g, pw, 0.02, d - 1, cx, 0.022, cz, 0xd8d2c4, { noShadow: true });
      for (const sx of [-1, 1]) {
        const ex = cx + sx * pw / 2, tx = cx + sx * (pw / 2 + 2.2);
        F.box(g, 0.35, 0.02, d - 1, ex - sx * 0.2, 0.026, cz, 0xf2c230, { noShadow: true });                 // mind the gap
        F.box(g, 3.6, 0.03, d, tx, 0.02, cz, 0x2a2a2c, { noShadow: true }); for (const rx of [-0.75, 0.75]) F.box(g, 0.08, 0.1, d, tx + rx, 0.04, cz, 0xa8aeb6, { metal: 0.7 });
        F.box(g, 0.3, 3.2, d, cx + sx * (w / 2 - 0.2), 0, cz, 0xe8e2d2); F.box(g, 0.05, 0.5, d - 2, cx + sx * (w / 2 - 0.36), 2.2, cz, lc[(sx + 1) / 2 % 3], { glow: 0.3 });
        if (sx > 0) {   // a metro train waiting with its doors shut
          F.box(g, 2.8, 2.5, d - 3, tx, 0.15, cz, 0xd8dce2, { metal: 0.3 }); F.box(g, 2.82, 0.9, d - 3.4, tx, 1.15, cz, 0x2a3550, { opacity: 0.85 });
          F.box(g, 2.84, 0.12, d - 3, tx, 0.95, cz, lc[2]); for (let z = z0 + 3; z < z1 - 2; z += 4.5) F.box(g, 0.04, 2.0, 1.3, tx - 1.42, 0.2, z, 0xf2c230);
        }
      }
      for (let z = z0 + 2.5; z < z1 - 1.5; z += 4.5) { F.box(g, 0.6, 3.2, 0.6, cx, 0, z, 0xb8b2a6); for (const s of F.bench(g, cx - 0.9, z + 1.5, -PI / 2, 1.6)) S.push(s); for (const s of F.bench(g, cx + 0.9, z + 1.5, PI / 2, 1.6)) S.push(s); }
      F.board(g, cx, z0 + 0.6, 0, Math.min(4, pw - 1), 0x0a0d12, 3);
      for (let z = z0 + 1.5; z < z1 - 1; z += 1.7) for (const sx of [-1, 1]) S.push({ x: cx + sx * (pw / 2 - 0.9), z, rot: sx > 0 ? -PI / 2 : PI / 2, pose: 'stand', use: 'wait', y: 0 });
      roam(4); break;
    }
    case 'escalators': {
      for (const sx of [-0.7, 0.7]) { const e = F.box(g, 1.1, 0.25, d - 1.4, cx + sx, 0, cz, 0x5a5e66, { metal: 0.5 }); e.rotation.x = -0.35; e.position.y = 0.6; for (const hx of [-0.55, 0.55]) { const r = F.box(g, 0.08, 1.0, d - 1.4, cx + sx + hx, 0, cz, 0x2a2a2a); r.rotation.x = -0.35; r.position.y = 1.1; } }
      F.box(g, w - 0.4, 0.5, 0.2, cx, 2.4, z0 + 0.3, 0x1e3a6e); roam(2); break;
    }
    case 'turbines': { for (const xx of grid(x0, x1, 6, 1)) add(F.turbine(g, xx, cz, 0)); F.pipeRun(g, x0 + 0.5, x1 - 0.5, z0 + 0.6, 3.0, 0xd8b04a); F.pipeRun(g, x0 + 0.5, x1 - 0.5, z1 - 0.6, 3.0, 0x3c78be); break; }
    case 'control': add(F.controlDesk(g, cx, z0 + 0.4, 0, Math.min(5, w - 1))); F.plant(g, x1 - 0.5, z1 - 0.5, false); break;
    case 'tanks': { for (const zz of grid(z0, z1, 4.6, 0.6)) for (const xx of grid(x0, x1, 4.6, 0.6)) F.tank(g, xx, zz, 1.6, 3.2, o.dirty ? 0x7a8a5a : 0x6a9ab8); F.pipeRun(g, x0 + 0.5, x1 - 0.5, cz, 2.8); for (let k = 0; k < 4; k++) S.push({ x: x0 + 1 + k * (w - 2) / 3, z: cz + 1.2, rot: PI, pose: 'stand', use: 'work', y: 0 }); break; }
    case 'sorting': { F.conveyor(g, x0 + 1, x1 - 1, cz); for (let xx = x0 + 1.5; xx < x1 - 1; xx += 1.6) { add({ x: xx, z: cz + 0.9, rot: PI, pose: 'serve', use: 'work', y: 0 }); } for (const xx of grid(x0, x1, 2.4, 0.4)) F.box(g, 1.6, 1.2, 1.4, xx, 0, z1 - 1, [0x3c9646, 0x3c64b4, 0xe8c040, 0x777777][Math.round(xx) & 3]); F.box(g, w - 2, 1.4, 2.0, cx, 0, z0 + 1.2, 0x6a6a5a); break; }
    case 'gallery': { for (const zz of grid(z0 + 1.5, z1 - 1, 3.4, 0)) for (const xx of grid(x0, x1, 3.8, 1)) add(F.plinth(g, xx, zz, 0, i++)); for (const xx of grid(x0, x1, 2.6, 0.6)) F.painting(g, xx, 1.2, z0 + 0.05, 0, 1.4, 1.0, i++); for (const zz of grid(z0, z1, 2.6, 0.6)) F.painting(g, x0 + 0.05, 1.2, zz, PI / 2, 1.2, 0.9, i++); roam(4); break; }
    case 'arcade': { if (o.darts) { F.box(g, 0.6, 0.6, 0.05, cx, 1.4, z0 + 0.05, 0x2a2a2a); F.cyl(g, 0.25, 0.04, cx, 1.45, z0 + 0.06, 0xd8c8a0).rotation.x = PI / 2; add([{ x: cx, z: z0 + 2.4, rot: PI, pose: 'throw', use: 'play', y: 0 }, { x: cx + 1, z: z0 + 2.8, rot: PI, pose: 'stand', use: 'play', y: 0 }]); F.box(g, 1.4, 0.75, 2.4, cx, 0, z1 - 2.0, 0x2a6a3a); break; }
      for (const xx of grid(x0, x1, 1.2, 0.3)) add(F.gameCabinet(g, xx, z0 + 0.1, 0, i++)); if (!o.small) for (const xx of grid(x0, x1, 1.2, 0.3)) if (d > 5) add(F.gameCabinet(g, xx, z1 - 0.1, PI, i++)); F.rug(g, cx, cz, w * 0.8, d * 0.4, 0x3a2a6a); break; }
    case 'lodge': { F.box(g, 2.2, 1.6, 0.8, cx, 0, z0 + 0.4, 0x7a7068); F.box(g, 1.2, 0.8, 0.3, cx, 0.2, z0 + 0.75, 0x1a1a1a); F.ball(g, 0.3, cx, 0.45, z0 + 0.7, 0xff8a2a, { basic: true }); add(F.sofa(g, cx, z0 + 3.0, PI, i, 3)); F.rug(g, cx, z0 + 2, 3, 2, 0x8a3a2a); for (const xx of grid(x0, x1, 2.6, 0.5)) add(F.diningTable(g, xx, z1 - 1.4, 0, i++)); break; }
    case 'park': {
      F.box(g, w, 0.02, d, cx, 0, cz, 0x5a9a4a, { noShadow: true }); F.box(g, 2.4, 0.03, d, cx, 0.026, cz, 0xc8b890, { noShadow: true }); F.box(g, w, 0.03, 2.4, cx, 0.026, cz, 0xc8b890, { noShadow: true });
      F.cyl(g, 2.0, 0.5, cx, 0, cz, 0xb8b0a0); F.cyl(g, 1.8, 0.05, cx, 0.5, cz, 0x5ab8d8, { opacity: 0.8 }); F.cyl(g, 0.15, 1.6, cx, 0.5, cz, 0xb8b0a0);
      for (let k = 0; k < 14; k++) { const a = k * 2.4, r = 6 + (k % 3) * 3; F.tree(g, cx + Math.cos(a) * r * (w / d), cz + Math.sin(a) * r * 0.8, 0.9 + (k % 3) * 0.2, k); }
      for (const [xx, zz, rr] of [[cx - 4, cz - 1.6, 0], [cx + 4, cz - 1.6, 0], [cx - 4, cz + 1.6, PI], [cx + 4, cz + 1.6, PI], [cx - 9, cz - 1.6, 0], [cx + 9, cz - 1.6, 0], [cx - 9, cz + 1.6, PI], [cx + 9, cz + 1.6, PI], [cx - 2.0, z0 + 2.5, PI / 2], [cx + 2.0, z1 - 2.5, -PI / 2]]) add(F.bench(g, xx, zz, rr, 2));
      for (const [xx, zz] of [[x0 + 4, z0 + 4], [x1 - 4, z0 + 4], [x0 + 5, z1 - 4], [x1 - 5, z1 - 4]]) { F.box(g, 1.8, 0.02, 1.4, xx, 0.03, zz, [0xd23a2a, 0x3c64b4][Math.round(xx) & 1], { noShadow: true }); F.box(g, 0.4, 0.3, 0.3, xx + 0.5, 0.04, zz - 0.3, 0x9c6b45); for (const [a, b, r] of [[-0.4, 0.3, PI], [0.4, -0.2, 0]]) S.push({ x: xx + a, z: zz + b, rot: r, pose: 'sit', use: 'rest', y: 0.06 }); }
      roam(16); break;
    }
    case 'cemetery': { F.box(g, w, 0.02, d, cx, 0, cz, 0x4a7a3a, { noShadow: true }); F.box(g, 1.8, 0.03, d, cx, 0.026, cz, 0xa8a090, { noShadow: true }); let k = 0; for (const zz of grid(z0, z1, 2.4, 0.6)) for (const xx of grid(x0, x1, 1.4, 0.6)) if (Math.abs(xx - cx) > 1.4) F.grave(g, xx, zz, 0, k++); for (const xx of [x0 + 1, x1 - 1]) F.tree(g, xx, z0 + 1, 1.1, 3); roam(6); for (const s of S) s.pose = 'mourn'; break; }
    case 'site': { F.box(g, w, 0.02, d, cx, 0, cz, 0x8a7a5a, { noShadow: true }); for (const [xx, zz] of [[x0 + 2, z0 + 2], [x1 - 2, z0 + 2], [x0 + 2, z1 - 2], [x1 - 2, z1 - 2]]) F.box(g, 0.4, 6, 0.4, xx, 0, zz, 0x8a8a8a); F.box(g, w - 3.6, 0.3, d - 3.6, cx, 3, cz, 0x9a9a9a); F.box(g, 2, 0.8, 1.2, x0 + 3, 0, z1 - 3, 0xe8c040); for (let k = 0; k < 6; k++) S.push({ x: x0 + 3 + (k % 3) * (w - 6) / 2, z: cz + (k < 3 ? -2 : 2), rot: k, pose: 'serve', use: 'work', y: 0 }); break; }
    case 'core': F.stairs(g, cx - 0.9, cz, 0, H); F.elevator(g, cx + 0.9, z0 + 0.15, 0); break;
    default: roam(4);
  }
  return S;
}
const r2 = (w, d) => Math.min(w, d) * 0.75;

// ---------- walls ----------
const OPEN = new Set(['platforms', 'escalators', 'cafe_bar', 'bar', 'dining', 'lounge', 'hall', 'reception', 'concourse', 'checkin', 'gates', 'showroom', 'trading', 'bank_hall', 'gallery', 'arcade', 'shop', 'court_floor', 'park', 'cemetery', 'site', 'pools']);
const WALL_IN = 0xece6da, WALL_OUT = 0xe0d6c4;
/** A wall from (ax, az) to (bx, bz) with `doors` doorways of width `door` spaced along it. Interior walls are cut low. */
function wall(g, ax, az, bx, bz, H, door = 1.0, inner = true, doors = 1) {
  const len = Math.hypot(bx - ax, bz - az); if (len < 0.3) return;
  const h = inner ? 1.35 : H, t = 0.12, ux = (bx - ax) / len, uz = (bz - az) / len, col = inner ? WALL_IN : WALL_OUT;
  const gaps = []; if (door > 0) for (let k = 0; k < doors; k++) { const c = len * (k + 0.5) / doors; gaps.push([c - door / 2, c + door / 2]); }
  let s = 0; const segs = [];
  for (const [a, b] of gaps) { if (a > s) segs.push([s, a]); s = b; } if (s < len) segs.push([s, len]);
  for (const [a, b] of segs) { const m = (a + b) / 2, m2 = F.box(g, b - a, h, t, ax + ux * m, 0, az + uz * m, col); m2.rotation.y = -Math.atan2(uz, ux); m2.userData.inner = inner; }
  for (const [a, b] of gaps) { const m = (a + b) / 2, f = F.box(g, b - a + 0.2, 0.08, t + 0.04, ax + ux * m, h - 0.08, az + uz * m, 0x8a6a4a); f.rotation.y = -Math.atan2(uz, ux); }
}

/** Build one floor: slab, outer walls with windows, inner walls, the zones' furniture, lights. Returns { group, spots, walls }. */
export function buildFloor(plan, f, fi, night) {
  const g = new THREE.Group(), { W, D } = plan, H = STOREY, out = [], walls = [];
  const flr = plan.vehicle ? plan.vehicle.floor : f.deck ? 0xb08a5a : [0xc8b89a, 0xb8c0c8, 0xd8ccb4, 0xa89070][fi % 4];
  if (!plan.vehicle) F.box(g, W + 0.3, 0.25, D + 0.3, 0, -0.25, 0, plan.outdoor ? 0x6a8a4a : 0x8a8a84); else if (!f.deck) F.box(g, W, 0.12, D, 0, -0.12, 0, 0x5a5e66);
  if (!plan.outdoor) F.box(g, W, 0.02, D, 0, 0, 0, flr, { rough: 0.6, noShadow: true });
  if (f.deck) { // a boat: a railing all round, a bow
    for (const sx of [-1, 1]) { F.box(g, 0.06, 1.0, D, sx * W / 2, 0, 0, 0xffffff); F.box(g, 0.1, 0.06, D, sx * W / 2, 1.0, 0, 0x8a5a3c); }
    F.box(g, W, 1.0, 0.06, 0, 0, -D / 2, 0xffffff); F.cyl(g, W / 2, 0.25, 0, -0.25, D / 2, 0xffffff);
  }
  let i = fi * 37;
  for (const [a0, b0, a1, b1, kind, o = {}] of f.zones) {
    const x0 = -W / 2 + a0 * W, z0 = -D / 2 + b0 * D, x1 = -W / 2 + a1 * W, z1 = -D / 2 + b1 * D;
    const spots = plan.vehicle ? fillVehicleZone(g, kind, x0, z0, x1, z1, o, i, plan) : fillZone(g, kind, x0, z0, x1, z1, o, i, H); i += 13;
    for (const s of spots) { s.zone = kind; out.push(s); }
    if (!o.open && !OPEN.has(kind) && !plan.outdoor && !f.deck && !plan.vehicle) {   // walls on the zone's inner edges, each with a doorway
      if (a0 > 0) wall(g, x0, z0, x0, z1, H, 1.0); if (b0 > 0) wall(g, x0, z0, x1, z0, H, 1.0);
    }
  }
  if (plan.vehicle) vehicleShell(g, plan, f, walls);
  else if (!plan.outdoor && !f.deck) {
    // Outer walls: four, each a separate group so the side facing the camera can be cut away.
    const sides = [[-W / 2, -D / 2, W / 2, -D / 2, 0, -1], [W / 2, -D / 2, W / 2, D / 2, 1, 0], [W / 2, D / 2, -W / 2, D / 2, 0, 1], [-W / 2, D / 2, -W / 2, -D / 2, -1, 0]];
    for (const [ax, az, bx, bz, nx, nz] of sides) {
      const wg = new THREE.Group(); g.add(wg); wg.userData.normal = new THREE.Vector3(nx, 0, nz);
      const len = Math.hypot(bx - ax, bz - az), ux = (bx - ax) / len, uz = (bz - az) / len, rot = -Math.atan2(uz, ux);
      const piece = (s0, s1, y0, h, col, o) => { const m = (s0 + s1) / 2; const b = F.box(wg, s1 - s0, h, 0.25, ax + ux * m, y0, az + uz * m, col, o); b.rotation.y = rot; return b; };
      piece(0, len, 0, 0.95, WALL_OUT); piece(0, len, 2.65, H - 2.65, WALL_OUT);
      const n = Math.floor(len / 2.2);
      for (let k = 0; k <= n; k++) piece(k * len / n - 0.25, k * len / n + 0.25, 0.95, 1.7, WALL_OUT);   // piers between windows
      piece(0, len, 0.95, 1.7, night ? 0x2a3550 : 0x9ad0f0, { opacity: 0.28, rough: 0.05 });               // glazing
      piece(0, len, 0.92, 0.06, 0xffffff);   // sills
      walls.push(wg);
    }
  }
  return { group: g, spots: out, walls };
}
