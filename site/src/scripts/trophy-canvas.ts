// A trophy on a canvas that the processor paints and not the graphics card (willReadFrequently): a third of a millisecond for a frame, and the same picture. Drawn as an SVG its many kinds of gradients have to be compiled by the
// card when they are seen for the first time, and a page on which something moves then stands still, a tenth of a second for each trophy that comes in. size: device pixels, and film.resize(size, size) for another
import lottie, { type AnimationItem } from 'lottie-web/build/player/lottie_light_canvas';
import { film } from './tgs';
export async function trophy(canvas: HTMLCanvasElement, id: string, size: number): Promise<AnimationItem> {
  const animationData = await film(id); canvas.width = canvas.height = size;
  return lottie.loadAnimation({ renderer: 'canvas', loop: false, autoplay: false, animationData, rendererSettings: { context: canvas.getContext('2d', { willReadFrequently: true })!, clearCanvas: true, dpr: 1 } } as Parameters<typeof lottie.loadAnimation>[0]);
}
