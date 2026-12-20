import {
  WALLPAPER_PRESETS,
  type CustomWallpaperData,
  type WallpaperPreset,
  type WallpaperPresetId,
} from '../../engine/wallpaper';

export const SUPPORTED_WINDOWS_DATA_URL_RE = /^data:image\/(png|jpeg|jpg|webp|bmp);base64,/i;

export function readBlobAsDataUrl(blob: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      if (typeof reader.result === 'string') {
        resolve(reader.result);
      } else {
        reject(new Error('No se pudo leer la imagen como data URL'));
      }
    };
    reader.onerror = () => reject(reader.error ?? new Error('Error al leer la imagen'));
    reader.readAsDataURL(blob);
  });
}

export function imageUrlToPngDataUrl(imageUrl: string): Promise<string> {
  return new Promise((resolve, reject) => {
    const img = new Image();
    img.crossOrigin = 'anonymous';
    img.onload = () => {
      const w = img.naturalWidth > 0 ? img.naturalWidth : 1920;
      const h = img.naturalHeight > 0 ? img.naturalHeight : 1080;
      const canvas = document.createElement('canvas');
      canvas.width = w;
      canvas.height = h;
      const ctx = canvas.getContext('2d');
      if (!ctx) {
        reject(new Error('No se pudo inicializar el lienzo 2D'));
        return;
      }
      ctx.drawImage(img, 0, 0, w, h);
      resolve(canvas.toDataURL('image/png'));
    };
    img.onerror = () => reject(new Error('No se pudo cargar la imagen'));
    img.src = imageUrl;
  });
}

export function imageDataUrlToPngBlob(dataUrl: string): Promise<Blob | null> {
  return new Promise((resolve) => {
    const img = new Image();
    img.onload = () => {
      const w = Math.max(1, img.naturalWidth || 320);
      const h = Math.max(1, img.naturalHeight || 240);
      const canvas = document.createElement('canvas');
      canvas.width = w;
      canvas.height = h;
      const ctx = canvas.getContext('2d');
      if (!ctx) {
        resolve(null);
        return;
      }
      ctx.drawImage(img, 0, 0, w, h);
      canvas.toBlob((b) => resolve(b), 'image/png');
    };
    img.onerror = () => resolve(null);
    img.src = dataUrl;
  });
}

export async function writePngBlobToSystemClipboard(pngBlob: Blob): Promise<boolean> {
  if (
    typeof navigator === 'undefined' ||
    !navigator.clipboard?.write ||
    typeof ClipboardItem === 'undefined'
  ) {
    return false;
  }
  try {
    let ensuredBlob = pngBlob;
    if (ensuredBlob.type !== 'image/png') {
      const url = URL.createObjectURL(ensuredBlob);
      try {
        const converted = await imageDataUrlToPngBlob(url);
        if (!converted) return false;
        ensuredBlob = converted;
      } finally {
        URL.revokeObjectURL(url);
      }
    }
    await navigator.clipboard.write([
      new ClipboardItem({ 'image/png': ensuredBlob }),
    ]);
    return true;
  } catch {
    return false;
  }
}

export function downloadBlobFile(blob: Blob, fileName: string): void {
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = fileName;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  window.setTimeout(() => URL.revokeObjectURL(url), 4000);
}

export function measureImageDimensions(imageUrl: string): Promise<{ width: number; height: number }> {
  if (typeof Image === 'undefined') return Promise.resolve({ width: 0, height: 0 });
  return new Promise((resolve) => {
    const img = new Image();
    img.onload = () => resolve({ width: img.naturalWidth || 0, height: img.naturalHeight || 0 });
    img.onerror = () => resolve({ width: 0, height: 0 });
    img.src = imageUrl;
  });
}

export async function resolveWallpaperPayloadForWindows(
  presetId: WallpaperPresetId,
  customWallpaper: CustomWallpaperData | null
): Promise<{ dataUrl: string; name: string }> {
  if (presetId === 'custom' && customWallpaper?.url) {
    const name = customWallpaper.name || 'custom';
    if (SUPPORTED_WINDOWS_DATA_URL_RE.test(customWallpaper.url)) {
      return { dataUrl: customWallpaper.url, name };
    }
    const pngDataUrl = await imageUrlToPngDataUrl(customWallpaper.url);
    return { dataUrl: pngDataUrl, name };
  }

  const preset: WallpaperPreset =
    WALLPAPER_PRESETS.find((p) => p.id === presetId) ?? WALLPAPER_PRESETS[0];
  if (preset.kind === 'image' && preset.imageUrl) {
    try {
      const resp = await fetch(preset.imageUrl);
      if (resp.ok) {
        const blob = await resp.blob();
        const rawDataUrl = await readBlobAsDataUrl(blob);
        if (SUPPORTED_WINDOWS_DATA_URL_RE.test(rawDataUrl)) {
          return { dataUrl: rawDataUrl, name: preset.id };
        }
      }
    } catch {
      // Fall back to canvas PNG export below
    }
    const pngDataUrl = await imageUrlToPngDataUrl(preset.imageUrl);
    return { dataUrl: pngDataUrl, name: preset.id };
  }

  const width = 1920;
  const height = 1080;
  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext('2d');
  if (!ctx) {
    throw new Error('No se pudo inicializar el lienzo 2D');
  }

  if (preset.id === 'daylight') {
    const linear = ctx.createLinearGradient(0, 0, width, height);
    linear.addColorStop(0, '#f8fafc');
    linear.addColorStop(0.55, '#dbeafe');
    linear.addColorStop(1, '#e2e8f0');
    ctx.fillStyle = linear;
    ctx.fillRect(0, 0, width, height);

    const radial = ctx.createRadialGradient(
      width * 0.18,
      height * 0.12,
      0,
      width * 0.18,
      height * 0.12,
      width * 0.78
    );
    radial.addColorStop(0, 'rgba(255, 255, 255, 1)');
    radial.addColorStop(0.46, 'rgba(228, 237, 248, 0.85)');
    radial.addColorStop(1, 'rgba(198, 215, 238, 0.65)');
    ctx.fillStyle = radial;
    ctx.fillRect(0, 0, width, height);
  } else {
    ctx.fillStyle = '#07080c';
    ctx.fillRect(0, 0, width, height);
    const radial = ctx.createRadialGradient(width * 0.5, 0, 0, width * 0.5, 0, width * 0.65);
    radial.addColorStop(0, '#232838');
    radial.addColorStop(0.56, '#11141c');
    radial.addColorStop(1, '#07080c');
    ctx.fillStyle = radial;
    ctx.fillRect(0, 0, width, height);
  }

  return { dataUrl: canvas.toDataURL('image/png'), name: preset.id };
}
