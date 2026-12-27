import { useRef } from 'react';
import { ChevronDown, Download, FileCode2, FileImage, FileText } from 'lucide-react';

async function png(svg: Blob) {
  const image = new Image();
  image.src = URL.createObjectURL(svg);
  try {
    await image.decode();
    const canvas = document.createElement('canvas');
    const { naturalWidth: width, naturalHeight: height } = image;
    const scale = Math.min(2, 8192 / Math.max(width, height), Math.sqrt(16000000 / (width * height)));
    canvas.width = Math.max(1, Math.round(width * scale));
    canvas.height = Math.max(1, Math.round(height * scale));
    const context = canvas.getContext('2d');
    if (!context) throw new Error('Canvas unavailable');
    context.drawImage(image, 0, 0, canvas.width, canvas.height);
    return await new Promise<Blob>((resolve, reject) => canvas.toBlob(blob => blob ? resolve(blob) : reject()));
  } finally {
    URL.revokeObjectURL(image.src);
  }
}

export default function Export({ file, source, svg, notify }: {
  file: string;
  source: string;
  svg?: string;
  notify: (message: string) => void;
}) {
  const menu = useRef<HTMLDivElement>(null);

  async function save(extension: 'svg' | 'png' | 'd6s') {
    menu.current?.hidePopover();
    try {
      let blob: Blob;
      if (extension === 'd6s') {
        blob = new Blob([source], { type: 'text/plain;charset=utf-8' });
      } else {
        if (!svg) return;
        const drawing = new Blob([svg], { type: 'image/svg+xml' });
        blob = extension === 'png' ? await png(drawing) : drawing;
      }
      const link = document.createElement('a');
      link.href = URL.createObjectURL(blob);
      link.download = file + '.' + extension;
      link.click();
      setTimeout(() => URL.revokeObjectURL(link.href), 30000);
    } catch {
      notify('Export failed. Try downloading the SVG.');
    }
  }

  return <>
    <button className="export-button" popoverTarget="export-menu" aria-label="Export"><Download /><span>Export</span><ChevronDown /></button>
    <div popover="auto" id="export-menu" ref={menu}>
      <button disabled={!svg} onClick={() => save('svg')}><FileImage />SVG</button>
      <button disabled={!svg} onClick={() => save('png')}><FileText />PNG</button>
      <button onClick={() => save('d6s')}><FileCode2 />Source (.d6s)</button>
    </div>
  </>;
}
