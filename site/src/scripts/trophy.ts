// Plays one of the program's own animated trophies: const film = await trophy(element, 'first_copy')
import lottie, { type AnimationItem } from 'lottie-web/build/player/lottie_light';
import { film } from './tgs';
export async function trophy(el: Element, id: string, { loop = true, autoplay = true } = {}): Promise<AnimationItem> {
  return lottie.loadAnimation({ container: el, renderer: 'svg', loop, autoplay, animationData: await film(id) });
}
