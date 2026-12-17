const status = document.querySelector('#copy-status');

for (const button of document.querySelectorAll('.copy-button')) {
  button.hidden = false;
  button.addEventListener('click', async () => {
    const commands = button.closest('details').querySelector('code').textContent;
    const installRoute = button.closest('details').querySelector('summary').textContent;
    button.disabled = true;
    status.textContent = '';
    try {
      await navigator.clipboard.writeText(commands);
      status.textContent = `${installRoute} commands copied.`;
    } catch {
      status.textContent = `Could not copy ${installRoute} commands. Select and copy the text below.`;
    } finally {
      button.disabled = false;
    }
  });
}


const preview = document.querySelector('#board-image');
const theme = document.querySelector('#preview-theme');
let view = 'columns';
const views = {
  columns: { name: 'Columns layout', file: 'dashboard', benefit: 'Plan the work across your Board.', alt: 'Columns layout with ready work, blockers, claims, and review lanes' },
  queue: { name: 'Queue layout', file: 'queue', benefit: 'Review an Issue without losing context.', alt: 'Queue layout with an attention-first Issue list and the selected Issue details' },
};
function updatePreview() {
  const choice = views[view];
  const source = `${choice.file}${theme.value === 'dark' ? '-dark' : ''}.png`;
  preview.src = source;
  preview.alt = choice.alt;
  for (const link of document.querySelectorAll('#board-enlarge, #preview-original')) {
    link.href = source;
    link.dataset.title = `${choice.name} · ${theme.value === 'dark' ? 'Dark' : 'Light'} theme`;
  }
  document.querySelector('#preview-benefit').textContent = choice.benefit;
  document.querySelector('#preview-meta').textContent = `${choice.name} · ${theme.value === 'dark' ? 'Dark' : 'Light'} theme.`;
  for (const button of document.querySelectorAll('[data-view]')) button.setAttribute('aria-pressed', String(button.dataset.view === view));
}
for (const button of document.querySelectorAll('[data-view]')) button.addEventListener('click', () => {
  view = button.dataset.view;
  updatePreview();
});
theme.addEventListener('change', updatePreview);
document.querySelector('#preview-controls').hidden = false;
document.querySelector('#queue-fallback').hidden = true;

const viewer = document.querySelector('#image-viewer');
let imageOpener;
for (const link of document.querySelectorAll('[data-enlarge]')) link.addEventListener('click', event => {
  if (!viewer.showModal || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
  event.preventDefault();
  imageOpener = link;
  document.querySelector('#image-title').textContent = link.dataset.title;
  document.querySelector('#viewer-image').src = link.href;
  document.querySelector('#viewer-image').alt = link.querySelector('img')?.alt || link.dataset.title;
  document.querySelector('#viewer-original').href = link.href;
  viewer.showModal();
});
document.querySelector('#close-viewer').addEventListener('click', () => viewer.close());
viewer.addEventListener('close', () => imageOpener?.focus());
viewer.addEventListener('keydown', event => {
  if (event.key !== 'Tab') return;
  const first = document.querySelector('#close-viewer');
  const last = document.querySelector('#viewer-original');
  if (event.shiftKey && document.activeElement === first || !event.shiftKey && document.activeElement === last) {
    event.preventDefault();
    (event.shiftKey ? last : first).focus();
  }
});
