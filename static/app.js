const $ = (selector, root = document) => root.querySelector(selector);
const $$ = (selector, root = document) => [...root.querySelectorAll(selector)];

const HISTORY_CACHE = 'htmx-history-cache';
const TOAST_MS = 5000;

let toastTimer;
const toast = text => {
  clearTimeout(toastTimer);
  $('.toast').textContent = text;
  $('.toast').hidden = false;
  toastTimer = setTimeout(() => { $('.toast').hidden = true; }, TOAST_MS);
};

const forgetHistory = () => sessionStorage.removeItem(HISTORY_CACHE);
const showOffline = () => toast('yume-log is not running');

const postText = async (url, text) => {
  forgetHistory();
  const response = await fetch(url, { method: 'POST', body: new URLSearchParams({ text }), keepalive: true });
  if (!response.ok) toast(await response.text());
};

const closeDialog = async dialog => {
  dialog.classList.add('leaving');
  await Promise.allSettled(dialog.getAnimations().map(animation => animation.finished));
  dialog.close();
  dialog.classList.remove('leaving');
};

const viewer = {
  shot: null,
  shots: () => $$('[data-shot]'),
  open(shot) {
    $('.stage').replaceChildren(this.picture(shot));
    this.describe(shot);
    $('#viewer').showModal();
  },
  picture(shot) {
    const picture = new Image();
    picture.src = shot.href;
    picture.alt = shot.dataset.description;
    return picture;
  },
  async turn(shot, from) {
    this.describe(shot);
    const picture = this.picture(shot);
    picture.dataset.from = from;
    await picture.decode().catch(() => {});
    if (this.shot === shot) $('.stage').replaceChildren(picture);
  },
  describe(shot) {
    this.saveDescription();
    this.shot = shot;
    const shots = this.shots();
    const alone = shots.length === 1;
    $('#description').value = shot.dataset.description;
    $('#viewer-title').textContent = alone ? $('#page h1').textContent : `${shots.indexOf(shot) + 1} of ${shots.length}`;
    $$('#viewer [data-step]').forEach(button => { button.hidden = alone; });
  },
  step(by) {
    const shots = this.shots();
    if (shots.length === 1) return;
    this.turn(shots.at((shots.indexOf(this.shot) + by) % shots.length), by > 0 ? 'next' : 'previous');
  },
  saveDescription() {
    const text = $('#description').value.trim();
    if (!this.shot || text === this.shot.dataset.description) return;
    this.shot.dataset.description = text;
    postText(this.shot.dataset.shot, text).catch(showOffline);
  },
  closed() {
    this.saveDescription();
    this.shot = null;
  },
  remove() {
    if (!window.confirm('Remove this screenshot?')) return;
    const url = this.shot.dataset.shot;
    this.shot = null;
    closeDialog($('#viewer'));
    htmx.ajax('DELETE', url, { source: '[data-panel=screenshots]', target: '[data-panel=screenshots]', swap: 'outerHTML' });
  },
};

const syncNav = () => {
  const current = $('#page').dataset.list;
  $('.pill').classList.add('sliding');
  $$('.topbar nav a').forEach(link => {
    if (link.pathname === current) link.setAttribute('aria-current', 'page');
    else link.removeAttribute('aria-current');
  });
};

const flipDate = date => date.split('-').reverse().join('-');

const openCalendar = field => {
  const picker = $('[type=date]', field);
  picker.value = flipDate($('.field', field).value);
  picker.showPicker();
};

document.addEventListener('change', event => {
  if (event.target.matches('.date [type=date]')) $('.field', event.target.closest('.date')).value = flipDate(event.target.value);
  if (event.target.id === 'description') viewer.saveDescription();
});

document.addEventListener('cancel', event => {
  if (!event.target.matches('dialog')) return;
  event.preventDefault();
  closeDialog(event.target);
}, true);

document.addEventListener('close', event => {
  if (event.target.id === 'viewer') viewer.closed();
}, true);

window.addEventListener('pagehide', () => viewer.saveDescription());

document.addEventListener('click', event => {
  const shot = event.target.closest('[data-shot]');
  if (shot) {
    event.preventDefault();
    viewer.open(shot);
    return;
  }
  const button = event.target.closest('button');
  if (!button) return;
  if ('close' in button.dataset) closeDialog(button.closest('dialog'));
  if ('remove' in button.dataset) viewer.remove();
  if ('calendar' in button.dataset) openCalendar(button.closest('.date'));
  if (button.dataset.step) viewer.step(Number(button.dataset.step));
});

document.addEventListener('keydown', event => {
  const step = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
  if (step && $('#viewer').open && event.target.id !== 'description') viewer.step(step);
});

document.addEventListener('input', event => {
  if (event.target.id !== 'search') return;
  const query = event.target.value.trim().toLowerCase();
  $$('[data-name]').forEach(card => { card.hidden = !card.dataset.name.toLowerCase().includes(query); });
});

const hasUnsavedText = () => $$('.writing :is(input, textarea).field').some(field => field.value !== field.defaultValue);

const mayLeave = () => !hasUnsavedText() || window.confirm('Leave without saving your text?');

document.addEventListener('htmx:confirm', event => {
  if (event.detail.target.id === 'page' && !mayLeave()) event.preventDefault();
});

let shownUrl = window.location.href;
const rememberUrl = () => { shownUrl = window.location.href; };
document.addEventListener('htmx:pushedIntoHistory', rememberUrl);
document.addEventListener('htmx:replacedInHistory', rememberUrl);

window.addEventListener('popstate', event => {
  if (mayLeave()) {
    rememberUrl();
    return;
  }
  event.stopImmediatePropagation();
  history.pushState({ htmx: true }, '', shownUrl);
});

window.addEventListener('beforeunload', event => {
  if (hasUnsavedText()) event.preventDefault();
});

document.addEventListener('htmx:afterRequest', event => {
  if (event.detail.requestConfig.verb !== 'get') forgetHistory();
});

document.addEventListener('htmx:afterSwap', event => {
  const swapped = event.detail.target?.id;
  if (swapped === 'dialog-slot') $('#dialog-slot dialog').showModal();
  if (swapped === 'page') {
    $('#dialog-slot').replaceChildren();
    syncNav();
    popHeart(event.detail.requestConfig?.path);
  }
});

const popHeart = path => {
  if (path?.endsWith('/fav')) $(`[hx-post="${path}"].on`)?.classList.add('popping');
};

const panelOf = name => $(`[data-panel="${name}"]`);
let leaving = null;

const morphPanel = async (panel, fromHeight) => {
  panel.style.setProperty('--from', `${fromHeight}px`);
  panel.style.setProperty('--to', `${panel.offsetHeight}px`);
  panel.classList.add('growing');
  const editor = $('[name=text]', panel);
  editor?.focus({ preventScroll: true });
  editor?.setSelectionRange(editor.value.length, editor.value.length);
  await Promise.allSettled(panel.getAnimations().map(animation => animation.finished));
  panel.classList.remove('growing');
  if (editor) panel.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
};

document.addEventListener('htmx:beforeSwap', event => {
  const { target } = event.detail;
  leaving = target.dataset.panel ? { name: target.dataset.panel, height: target.offsetHeight } : null;
});

document.addEventListener('htmx:afterSwap', () => {
  if (leaving) morphPanel(panelOf(leaving.name), leaving.height);
  leaving = null;
});

document.addEventListener('htmx:responseError', event => toast(event.detail.xhr.responseText));
document.addEventListener('htmx:sendError', showOffline);
