import { useEditorStore } from '../../state/editor-store';
import { BOARD_LAYERS } from './layers';

/** Ephemeral layer visibility toggles; never persisted to the API. */
export function LayerPalette() {
  const hiddenLayers = useEditorStore((state) => state.hiddenLayers);
  const toggleLayer = useEditorStore((state) => state.toggleLayer);

  return (
    <div className="layer-palette" role="group" aria-label="Layers">
      <h2 className="layer-palette__title">Layers</h2>
      <ul className="layer-palette__list">
        {BOARD_LAYERS.map((layer) => {
          const visible = hiddenLayers[layer.key] !== true;
          return (
            <li key={layer.key}>
              <label className="layer-toggle">
                <input type="checkbox" checked={visible} onChange={() => toggleLayer(layer.key)} />
                <span>{layer.key}</span>
              </label>
            </li>
          );
        })}
      </ul>
    </div>
  );
}
