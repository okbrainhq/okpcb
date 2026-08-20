import { useEffect, useMemo, useRef } from 'react';
import { prepareKernelSvg } from './svg-contract';
import { useEditorStore } from '../state/editor-store';
import { ErrorNotice } from '../components/ErrorNotice';

export interface LayerSelector {
  readonly key: string;
  readonly selector: string;
}

const NO_LAYERS: readonly LayerSelector[] = [];

interface SvgProjectionProps {
  readonly text: string;
  readonly projectId: string;
  readonly revision: number;
  readonly label: string;
  readonly layerSelectors?: readonly LayerSelector[];
}

/**
 * Verifies + sanitizes kernel SVG, mounts it, and applies ephemeral layer
 * visibility. Selection/hover styling is deliberately left to a separate
 * overlay; this component never rewrites SVG geometry or persists attributes.
 */
export function SvgProjection({
  text,
  projectId,
  revision,
  label,
  layerSelectors = NO_LAYERS,
}: SvgProjectionProps) {
  const prepared = useMemo(
    () => prepareKernelSvg(text, projectId, revision),
    [text, projectId, revision],
  );
  const hostRef = useRef<HTMLDivElement>(null);
  const hiddenLayers = useEditorStore((state) => state.hiddenLayers);

  useEffect(() => {
    const host = hostRef.current;
    if (!host) return;
    const svg = host.querySelector('svg');
    if (!svg) return;
    for (const { key, selector } of layerSelectors) {
      const hidden = hiddenLayers[key] === true;
      const nodes = svg.querySelectorAll(selector);
      for (const node of nodes) {
        if (hidden) node.setAttribute('display', 'none');
        else node.removeAttribute('display');
      }
    }
  }, [hiddenLayers, layerSelectors, prepared]);

  if (!prepared.ok) {
    return <ErrorNotice message="SVG verification failed" detail={prepared.reason} />;
  }

  return (
    <div
      ref={hostRef}
      className="svg-projection"
      role="img"
      aria-label={label}
      dangerouslySetInnerHTML={{ __html: prepared.html }}
    />
  );
}
