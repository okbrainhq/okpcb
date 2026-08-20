// The board SVG layer groups, keyed by the kernel's `data-layer` values plus
// the special drill/outline groups. Visibility is ephemeral only.

import type { LayerSelector } from '../../render/SvgProjection';

export const BOARD_LAYERS: readonly LayerSelector[] = [
  { key: 'F.Cu', selector: '[data-layer="F.Cu"]' },
  { key: 'In1.Cu', selector: '[data-layer="In1.Cu"]' },
  { key: 'In2.Cu', selector: '[data-layer="In2.Cu"]' },
  { key: 'B.Cu', selector: '[data-layer="B.Cu"]' },
  { key: 'F.Mask', selector: '[data-layer="F.Mask"]' },
  { key: 'B.Mask', selector: '[data-layer="B.Mask"]' },
  { key: 'F.Paste', selector: '[data-layer="F.Paste"]' },
  { key: 'B.Paste', selector: '[data-layer="B.Paste"]' },
  { key: 'F.SilkS', selector: '[data-layer="F.SilkS"]' },
  { key: 'B.SilkS', selector: '[data-layer="B.SilkS"]' },
  { key: 'F.Fab', selector: '[data-layer="F.Fab"]' },
  { key: 'B.Fab', selector: '[data-layer="B.Fab"]' },
  { key: 'F.CrtYd', selector: '[data-layer="F.CrtYd"]' },
  { key: 'B.CrtYd', selector: '[data-layer="B.CrtYd"]' },
  { key: 'User.Drawings', selector: '[data-layer="User.Drawings"]' },
  { key: 'User.Comments', selector: '[data-layer="User.Comments"]' },
  { key: 'drills', selector: '#layer-drills' },
  { key: 'outline', selector: '#layer-outline' },
];
