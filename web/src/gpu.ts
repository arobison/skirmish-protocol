// The WebGPU check (ADR 0021): no WebGPU, or no usable adapter, means a
// message instead of a battlefield.

/** The browsers that work, in one string to update (design.md). */
export const SUPPORTED_BROWSERS =
  'Chrome or Edge 113 or later, Safari 26 or later, or Firefox 141 or later on Windows';

export const NO_WEBGPU_MESSAGE =
  `This game needs WebGPU, which this browser doesn't offer or can't use. ` +
  `Open it in ${SUPPORTED_BROWSERS}.`;

/** The part of `navigator.gpu` the check needs. */
export interface GpuLike {
  requestAdapter(): Promise<unknown>;
}

/** Whether the browser offers WebGPU with a usable adapter. */
export async function hasUsableWebGpu(gpu: GpuLike | undefined | null): Promise<boolean> {
  if (!gpu) return false;
  try {
    return (await gpu.requestAdapter()) != null;
  } catch {
    return false;
  }
}

/** Replaces the page's content with the no-WebGPU message. */
export function showNoWebGpu(root: HTMLElement): void {
  root.replaceChildren();
  const box = root.ownerDocument.createElement('div');
  box.className = 'notice';
  box.setAttribute('role', 'alert');
  box.textContent = NO_WEBGPU_MESSAGE;
  root.append(box);
}
