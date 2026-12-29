'use strict';
const one = selector => document.querySelector(selector);
const all = selector => Array.from(document.querySelectorAll(selector));

const menu = one('#menu');
const toggle = one('#toggle');
function showMenu(open) {
  menu.classList.toggle('open', open);
  toggle.setAttribute('aria-expanded', String(open));
}
toggle.onclick = () => showMenu(!menu.classList.contains('open'));
document.addEventListener('click', event => {
  if (!toggle.contains(event.target)) showMenu(false);
});
document.addEventListener('keydown', event => {
  if (event.key === 'Escape' && menu.classList.contains('open')) {
    showMenu(false);
    toggle.focus();
  }
});

const nav = all('nav a');
function noteSection() {
  const active = nav.filter(link => one(link.hash).getBoundingClientRect().top <= 125).pop();
  nav.forEach(link => {
    if (link === active && one('#get').getBoundingClientRect().top > 125)
      link.setAttribute('aria-current', 'location');
    else link.removeAttribute('aria-current');
  });
}
window.addEventListener('scroll', noteSection, {passive:true});
noteSection();

const artwork = all('.art img');
const captions = [['Kingfisher','Canvas'], ['Breaking wave','Photo']];
let selected = 0;
function cycle(delta) {
  selected = (selected + delta + artwork.length) % artwork.length;
  artwork.forEach((image, i) => image.classList.toggle('current', i === selected));
  [one('#piece').textContent, one('#artist').textContent] = captions[selected];
}
one('#prev').onclick = () => cycle(-1);
one('#next').onclick = () => cycle(1);

const tabs = all('[role="tab"]');
function select(tab) {
  if (tab.id !== 't-audio') one('#audio audio')?.pause();
  tabs.forEach(button => {
    const current = button === tab;
    button.setAttribute('aria-selected', String(current));
    button.tabIndex = current ? 0 : -1;
    document.getElementById(button.getAttribute('aria-controls')).hidden = !current;
  });
}
tabs.forEach((tab,i) => {
  tab.onclick = () => select(tab);
  tab.onkeydown = event => {
    const next = {ArrowLeft:i-1, ArrowRight:i+1, Home:0, End:tabs.length-1}[event.key];
    if (next === undefined) return;
    event.preventDefault();
    const button = tabs[(next + tabs.length) % tabs.length];
    select(button);
    button.focus();
  };
});
function deepLink() {
  const target = tabs.find(t => t.getAttribute('aria-controls') === location.hash.slice(1));
  if (target) {
    select(target);
    one('#apps').scrollIntoView();
  }
}
window.addEventListener('hashchange', deepLink);
deepLink();

const viewer = one('#lightbox');
all('.shot').forEach(button => {
  button.onclick = () => {
    const screen = button.querySelector('img');
    const enlarged = viewer.querySelector('img');
    enlarged.src = screen.src;
    enlarged.alt = screen.alt;
    viewer.showModal();
  };
});
one('#license').onclick = () => one('#terms').showModal();
all('dialog').forEach(dialog => {
  dialog.querySelector('.dismiss').onclick = () => dialog.close();
  dialog.onclick = event => {
    if (event.target === dialog) dialog.close();
  };
});
