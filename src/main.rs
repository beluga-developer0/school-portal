#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop};
use tao::window::WindowBuilder;
use wry::{WebView, WebViewBuilder};

const PORT: u16 = 47821;

const INDEX_HTML: &str = r##"<!DOCTYPE html><html lang="ru"><head><meta http-equiv="Content-Type" content="text/html; charset=UTF-8"><style rel="stylesheet" type="text/css">@charset "utf-8";

:root { --blue: #2463eb; --navy: #172b4d; --ink: #17243a; --muted: #718096; --line: #e6ebf2; --bg: #f4f7fb; --white: #fff; --cyan: #eaf3ff; --green: #16a36a; --red: #e05252; --amber: #d28a16; --shadow: 0 10px 28px rgba(27,53,92,.07); }

* { box-sizing: border-box; }

body { margin: 0px; background: var(--bg); color: var(--ink); font: 14px / 1.45 Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Arial, sans-serif; }

button, input, select, textarea { font: inherit; }

button { cursor: pointer; border: 0px; }

.hidden { display: none !important; }

.login-wrap { min-height: 100vh; display: grid; grid-template-columns: 1.05fr 0.95fr; background: rgb(255, 255, 255); }

.login-art { background: linear-gradient(145deg, rgb(23, 59, 143), rgb(36, 99, 235) 60%, rgb(83, 167, 255)); color: rgb(255, 255, 255); padding: 7vw; display: flex; flex-direction: column; justify-content: space-between; position: relative; overflow: hidden; }

.login-art::after, .login-art::before { content: ""; position: absolute; border: 1px solid rgba(255, 255, 255, 0.145); border-radius: 50%; width: 520px; height: 520px; right: -170px; bottom: -180px; }

.login-art::before { width: 360px; height: 360px; right: 80px; bottom: -220px; }

.brand { font-size: 20px; font-weight: 800; letter-spacing: 0.2px; }

.brand span { display: inline-grid; place-items: center; background: rgb(255, 255, 255); color: var(--blue); width: 34px; height: 34px; border-radius: 11px; margin-right: 10px; }

.art-copy { max-width: 510px; position: relative; z-index: 1; }

.art-copy h1 { font-size: clamp(34px, 4vw, 58px); line-height: 1.05; margin: 0px 0px 18px; }

.art-copy p { font-size: 17px; color: rgb(227, 237, 255); max-width: 440px; }

.art-foot { color: rgb(213, 228, 255); font-size: 12px; }

.login-panel { display: grid; place-items: center; padding: 32px; }

.login-box { width: min(410px, 100%); }

.login-box h2 { font-size: 28px; margin: 0px 0px 8px; }

.sub { color: var(--muted); margin: 0px 0px 28px; }

.field { display: grid; gap: 7px; margin: 14px 0px; }

.field label { font-weight: 650; font-size: 13px; }

.field input, .field select, .field textarea, .toolbar select, .toolbar input { width: 100%; border: 1px solid rgb(220, 227, 237); border-radius: 10px; padding: 11px 12px; background: rgb(255, 255, 255); color: var(--ink); outline: none; }

.field input:focus, .field select:focus, .field textarea:focus { border-color: var(--blue); box-shadow: rgba(36, 99, 235, 0.094) 0px 0px 0px 3px; }

.btn { border-radius: 10px; padding: 10px 15px; font-weight: 700; background: var(--blue); color: rgb(255, 255, 255); box-shadow: rgba(36, 99, 235, 0.125) 0px 5px 12px; }

.btn:hover { filter: brightness(0.96); }

.btn.secondary { background: rgb(237, 243, 255); color: rgb(36, 89, 197); box-shadow: none; }

.btn.ghost { background: rgb(255, 255, 255); color: rgb(66, 82, 107); border: 1px solid var(--line); box-shadow: none; }

.btn.danger { background: rgb(255, 240, 240); color: rgb(204, 51, 51); box-shadow: none; }

.btn.small { padding: 7px 10px; font-size: 12px; }

.demo-note { background: rgb(243, 247, 255); border: 1px solid rgb(220, 232, 255); color: rgb(83, 103, 131); border-radius: 12px; padding: 12px; margin-top: 18px; font-size: 12px; }

.app { min-height: 100vh; }

.topbar { height: 68px; background: rgb(255, 255, 255); border-bottom: 1px solid var(--line); display: flex; align-items: center; justify-content: space-between; padding: 0px 28px; position: sticky; top: 0px; z-index: 5; }

.top-brand { font-size: 17px; font-weight: 800; color: var(--navy); display: flex; align-items: center; gap: 10px; }

.logo { width: 34px; height: 34px; border-radius: 10px; background: linear-gradient(145deg, rgb(36, 99, 235), rgb(88, 165, 255)); display: grid; place-items: center; color: rgb(255, 255, 255); font-weight: 900; }

.top-right { display: flex; align-items: center; gap: 15px; }

.user-chip { display: flex; align-items: center; gap: 9px; }

.avatar { width: 34px; height: 34px; border-radius: 50%; background: rgb(232, 240, 255); color: rgb(36, 89, 197); display: grid; place-items: center; font-weight: 800; }

.user-meta { line-height: 1.25; }

.user-meta b { display: block; font-size: 12px; }

.user-meta small { color: var(--muted); font-size: 11px; }

.layout { display: grid; grid-template-columns: 245px 1fr; min-height: calc(-68px + 100vh); }

.sidebar { background: rgb(255, 255, 255); border-right: 1px solid var(--line); padding: 22px 14px; display: flex; flex-direction: column; gap: 5px; }

.side-label { font-size: 10px; text-transform: uppercase; letter-spacing: 1px; color: rgb(154, 167, 184); font-weight: 800; padding: 12px 12px 6px; }

.nav { display: flex; align-items: center; gap: 12px; padding: 11px 12px; border-radius: 9px; color: rgb(83, 100, 124); font-weight: 650; text-align: left; background: none; width: 100%; }

.nav .ico { width: 19px; text-align: center; font-size: 16px; }

.nav:hover { background: rgb(244, 247, 252); }

.nav.active { background: rgb(234, 241, 255); color: rgb(32, 88, 207); }

.side-bottom { margin-top: auto; border-top: 1px solid var(--line); padding: 15px 10px 0px; color: rgb(139, 152, 169); font-size: 11px; }

.main { padding: 28px; max-width: 1600px; width: 100%; margin: auto; }

.page-head { display: flex; justify-content: space-between; align-items: flex-start; gap: 20px; margin-bottom: 22px; }

.eyebrow { font-size: 11px; color: var(--blue); font-weight: 800; text-transform: uppercase; letter-spacing: 1px; }

.page-head h1 { font-size: 26px; margin: 4px 0px 5px; color: var(--navy); }

.page-head p { margin: 0px; color: var(--muted); }

.head-actions { display: flex; gap: 8px; flex-wrap: wrap; }

.grid { display: grid; gap: 16px; }

.stats { grid-template-columns: repeat(4, minmax(0px, 1fr)); margin-bottom: 18px; }

.stat, .card { background: rgb(255, 255, 255); border: 1px solid var(--line); border-radius: 14px; box-shadow: var(--shadow); }

.stat { padding: 17px 18px; }

.stat-top { display: flex; justify-content: space-between; color: var(--muted); font-size: 12px; }

.stat strong { display: block; font-size: 27px; color: var(--navy); margin: 8px 0px 1px; }

.stat small { color: rgb(138, 152, 170); }

.stat-icon { width: 34px; height: 34px; border-radius: 10px; background: rgb(238, 244, 255); display: grid; place-items: center; color: var(--blue); font-size: 17px; }

.two { grid-template-columns: 1.3fr 0.7fr; }

.card { padding: 18px; margin-bottom: 16px; }

.card-head { display: flex; justify-content: space-between; align-items: center; margin-bottom: 15px; gap: 10px; }

.card-head h3 { margin: 0px; font-size: 15px; color: var(--navy); }

.muted { color: var(--muted); }

.toolbar { display: flex; gap: 9px; align-items: center; flex-wrap: wrap; margin-bottom: 14px; }

.toolbar select, .toolbar input { width: auto; min-width: 145px; padding: 9px 10px; font-size: 12px; }

.table-wrap { overflow: auto; border: 1px solid var(--line); border-radius: 11px; }

table { width: 100%; border-collapse: separate; border-spacing: 0px; font-size: 12px; white-space: nowrap; }

th { background: rgb(247, 249, 252); color: rgb(102, 117, 139); font-weight: 750; text-align: left; padding: 12px 11px; border-bottom: 1px solid var(--line); position: sticky; top: 0px; z-index: 1; }

td { padding: 10px 11px; border-bottom: 1px solid rgb(237, 240, 245); background: rgb(255, 255, 255); }

tr:last-child td { border-bottom: 0px; }

tbody tr:hover td { background: rgb(251, 252, 255); }

.student-cell { display: flex; align-items: center; gap: 9px; min-width: 180px; }

.mini-avatar { width: 28px; height: 28px; border-radius: 50%; display: grid; place-items: center; background: rgb(237, 243, 255); color: rgb(49, 95, 186); font-size: 10px; font-weight: 800; }

.grade { display: inline-grid; place-items: center; min-width: 29px; height: 28px; border-radius: 8px; font-weight: 800; border: 1px solid transparent; cursor: pointer; }

.g5 { background: rgb(229, 247, 237); color: rgb(20, 132, 78); }

.g4 { background: rgb(237, 245, 255); color: rgb(40, 101, 200); }

.g3 { background: rgb(255, 245, 223); color: rgb(169, 109, 9); }

.g2 { background: rgb(255, 240, 240); color: rgb(197, 66, 66); }

.g0 { background: rgb(240, 242, 245); color: rgb(139, 150, 165); }

.grade:hover { outline: 2px solid rgba(36, 99, 235, 0.267); }

.grade-stack { display: flex; flex-wrap: wrap; gap: 4px; align-items: center; min-width: 76px; }

.grade-add { border: 1px dashed rgb(185, 201, 229); background: rgb(248, 250, 255); color: rgb(53, 104, 199); border-radius: 7px; min-width: 25px; height: 25px; font-weight: 800; }

.grade-kind { display: block; color: rgb(129, 144, 164); font-size: 9px; margin-top: 3px; max-width: 90px; white-space: normal; }

.grade-input { width: 40px; border: 1px solid var(--blue); border-radius: 7px; padding: 5px; text-align: center; }

.pill { display: inline-flex; padding: 4px 8px; border-radius: 20px; font-size: 10px; font-weight: 750; background: rgb(238, 243, 251); color: rgb(101, 117, 138); }

.pill.green { background: rgb(232, 248, 239); color: rgb(23, 132, 79); }

.pill.amber { background: rgb(255, 245, 223); color: rgb(166, 106, 10); }

.pill.red { background: rgb(255, 240, 240); color: rgb(197, 68, 68); }

.list { display: grid; gap: 10px; }

.list-row { display: flex; align-items: flex-start; gap: 11px; padding: 10px 0px; border-bottom: 1px solid rgb(238, 241, 245); }

.list-row:last-child { border: 0px; }

.list-icon { width: 34px; height: 34px; border-radius: 10px; background: rgb(238, 244, 255); display: grid; place-items: center; }

.list-row b { display: block; font-size: 12px; }

.list-row small { color: var(--muted); }

.empty { padding: 35px 20px; text-align: center; color: rgb(135, 148, 166); }

.empty b { display: block; color: rgb(82, 99, 123); margin-bottom: 5px; }

.notice { padding: 12px 14px; background: rgb(239, 246, 255); border: 1px solid rgb(220, 234, 255); color: rgb(82, 106, 142); border-radius: 10px; font-size: 12px; margin-bottom: 14px; }

.form-grid { display: grid; grid-template-columns: repeat(2, minmax(0px, 1fr)); gap: 0px 14px; }

.form-grid .field { margin: 8px 0px; }

.form-actions { display: flex; gap: 8px; margin-top: 12px; }

.day-card { border: 1px solid var(--line); border-radius: 11px; padding: 12px; display: grid; grid-template-columns: 58px 1fr auto; gap: 12px; align-items: center; margin-bottom: 9px; background: rgb(255, 255, 255); }

.day-time { font-weight: 800; color: var(--blue); }

.day-card b { font-size: 12px; }

.day-card small { display: block; color: var(--muted); }

.tabs { display: flex; gap: 5px; border-bottom: 1px solid var(--line); margin-bottom: 14px; }

.tab { padding: 10px 13px; background: none; color: rgb(115, 129, 151); font-weight: 700; border-bottom: 2px solid transparent; }

.tab.active { color: var(--blue); border-color: var(--blue); }

.toast { position: fixed; bottom: 22px; right: 22px; background: rgb(23, 43, 77); color: rgb(255, 255, 255); padding: 12px 17px; border-radius: 10px; box-shadow: var(--shadow); z-index: 20; font-size: 13px; }

.modal-back { position: fixed; inset: 0px; background: rgba(18, 33, 59, 0.4); display: grid; place-items: center; padding: 20px; z-index: 15; }

.modal { background: rgb(255, 255, 255); border-radius: 16px; padding: 22px; width: min(520px, 100%); box-shadow: rgba(16, 35, 68, 0.2) 0px 20px 60px; max-height: 90vh; overflow: auto; }

.modal h3 { margin: 0px 0px 15px; }

.modal-foot { display: flex; justify-content: flex-end; gap: 8px; margin-top: 15px; }

.small-muted { font-size: 11px; color: rgb(138, 151, 168); }

.attendance { display: flex; gap: 5px; }

.att { border: 1px solid var(--line); background: rgb(255, 255, 255); border-radius: 7px; padding: 6px 8px; font-size: 11px; }

.att.active { background: rgb(234, 241, 255); border-color: rgb(169, 197, 255); color: rgb(32, 88, 207); }

::-webkit-scrollbar { width: 12px; height: 12px; }
::-webkit-scrollbar-thumb { background: rgb(205, 214, 227); border-radius: 8px; border: 3px solid rgb(255, 255, 255); }
::-webkit-scrollbar-thumb:hover { background: rgb(180, 192, 210); }

.sync-badge { position: fixed; left: 16px; bottom: 16px; z-index: 30; font-size: 11px; padding: 6px 10px; border-radius: 8px; background: rgb(233, 247, 239); color: rgb(20, 121, 74); border: 1px solid rgb(199, 235, 214); }
.sync-badge.off { background: rgb(255, 240, 240); color: rgb(170, 51, 51); border-color: rgb(245, 211, 211); }

@media (max-width: 950px) {
  .layout { grid-template-columns: 1fr; }
  .sidebar { flex-direction: row; overflow: auto; border-right: 0px; border-bottom: 1px solid var(--line); padding: 8px; }
  .side-label, .side-bottom { display: none; }
  .nav { white-space: nowrap; width: auto; padding: 9px; }
  .main { padding: 18px; }
  .stats { grid-template-columns: repeat(2, 1fr); }
  .two { grid-template-columns: 1fr; }
}

@media (max-width: 600px) {
  .login-wrap { grid-template-columns: 1fr; }
  .login-art { display: none; }
  .topbar { padding: 0px 14px; }
  .user-meta { display: none; }
  .main { padding: 14px; }
  .page-head { display: block; }
  .head-actions { margin-top: 12px; }
  .stats { gap: 9px; }
  .stat { padding: 13px; }
  .stat strong { font-size: 22px; }
  .form-grid { grid-template-columns: 1fr; }
}</style>
<meta name="viewport" content="width=device-width,initial-scale=1">
<meta name="color-scheme" content="light">
<title>Школа Онлайн — учебный портал</title>
</head>
<body>
<div id="login" class="login-wrap">
 <section class="login-art"><div class="brand"><span>Ш</span> ШКОЛА ОНЛАЙН</div><div class="art-copy"><h1>Учёба.<br>Общение.<br>Результат.</h1><p>Единое цифровое пространство школы — журнал, расписание, задания и связь всех участников образовательного процесса.</p></div><div class="art-foot">Учебный портал · Демонстрационная локальная версия</div></section>
 <section class="login-panel"><div class="login-box"><div class="brand" style="color:#172b4d;margin-bottom:28px"><span style="background:#2463eb;color:#fff">Ш</span> ШКОЛА ОНЛАЙН</div><h2>Добро пожаловать</h2><p class="sub">Войдите в личный кабинет школы</p>
 <form id="loginForm"><div class="field"><label>Логин</label><input id="loginName" autocomplete="username" required="" placeholder="Введите логин"></div><div class="field"><label>Пароль</label><input id="loginPass" type="password" autocomplete="current-password" required="" placeholder="Введите пароль"></div><button class="btn" style="width:100%;margin-top:8px">Войти в систему →</button></form>
 <div id="firstAdmin" class="demo-note">Первый запуск: создайте учётную запись администратора. После входа добавьте пользователей и настройте классы.</div>
 <div class="demo-note"><b>Важно:</b> это демонстрационное приложение. Данные хранятся только на этом компьютере. Локальный вход не является защищённой серверной авторизацией; не используйте реальные пароли и персональные данные.</div>
 </div></section>
</div>
<div id="app" class="app hidden">
 <header class="topbar"><div class="top-brand"><div class="logo">Ш</div> Школа Онлайн <span class="pill" style="margin-left:3px">ПОРТАЛ</span></div><div class="top-right"><span class="small-muted" id="todayLabel"></span><div class="user-chip"><div class="avatar" id="userAvatar">У</div><div class="user-meta"><b id="userName">Пользователь</b><small id="userRole">Роль</small></div></div><button class="btn ghost small">Выйти</button></div></header>
 <div class="layout"><aside class="sidebar" id="sidebar"></aside><main class="main" id="main"></main></div>
</div>
<div id="modalRoot"></div><div id="toastRoot"></div>
<div id="syncBadge" class="sync-badge hidden"></div>
<script>
const $=s=>document.querySelector(s), today=()=>{let d=new Date();return d.getFullYear()+'-'+String(d.getMonth()+1).padStart(2,'0')+'-'+String(d.getDate()).padStart(2,'0')}, fmt=d=>{if(!d)return '';let x=new Date(d+'T12:00:00');return x.toLocaleDateString('ru-RU',{day:'2-digit',month:'2-digit'})};
const roles={student:'Ученик',parent:'Родитель',teacher:'Учитель',head:'Завуч',director:'Директор',admin:'Администратор'};
const navByRole={
 student:[['home','Обзор','⌂'],['diary','Мой дневник','▤'],['schedule','Расписание','▦'],['tasks','Домашние задания','✎'],['news','Объявления','◉']],
 parent:[['home','Обзор семьи','⌂'],['diary','Дневник ребёнка','▤'],['schedule','Расписание','▦'],['tasks','Домашние задания','✎'],['news','Объявления','◉']],
 teacher:[['home','Кабинет учителя','⌂'],['journal','Электронный журнал','▤'],['schedule','Моё расписание','▦'],['tasks','Задания','✎'],['attendance','Посещаемость','✓'],['news','Объявления','◉']],
 head:[['home','Панель завуча','⌂'],['journal','Электронный журнал','▤'],['schedule','Расписание','▦'],['attendance','Посещаемость','✓'],['reports','Аналитика','▥'],['news','Объявления','◉']],
 director:[['home','Панель директора','⌂'],['journal','Электронный журнал','▤'],['schedule','Расписание','▦'],['attendance','Посещаемость','✓'],['reports','Аналитика','▥'],['news','Объявления','◉']],
 admin:[['home','Главная','⌂'],['users','Пользователи','♙'],['classes','Классы','▦'],['assignments','Назначение предметов','♧'],['subjects','Предметы','◈'],['rooms','Кабинеты','▣'],['journal','Электронный журнал','▤'],['schedule','Расписание','▦'],['tasks','Задания','✎'],['attendance','Посещаемость','✓'],['news','Объявления','◉'],['reports','Экспорт и отчёты','⇩'],['data','Импорт и данные','⇧']]
};
let db, current=null, page='home', journalClass='all',journalSubject='all',journalPeriod='week';
const blank=()=>({users:[],classes:[],subjects:[],rooms:[],teacherAssignments:[],grades:[],lessons:[],tasks:[],attendance:[],news:[],years:['2026/2027'],activeYear:'2026/2027'});
let API_BASE=null, online=false, rev=0, pushTimer=null;
async function apiBase(){if(API_BASE!==null)return API_BASE;if(location.hostname==='127.0.0.1'||location.hostname==='localhost'){API_BASE='';return ''}for(let p=47821;p<47833;p++){try{const r=await fetch('http://127.0.0.1:'+p+'/api/rev',{cache:'no-store'});if(r.ok){API_BASE='http://127.0.0.1:'+p;return API_BASE}}catch(e){}}API_BASE='http://127.0.0.1:47821';return API_BASE}
function showSync(){const b=$('#syncBadge');if(!b)return;b.classList.remove('hidden');b.className='sync-badge'+(online?'':' off');b.textContent=online?'Синхронизация с приложением включена':'Нет связи с приложением — правки только в этом браузере'}
async function load(){const base=await apiBase();try{const r=await fetch(base+'/api/db',{cache:'no-store'});if(!r.ok)throw 0;const t=await r.text();db=(t&&t.trim().startsWith('{'))?JSON.parse(t):blank();online=true;rev=+(r.headers.get('X-Rev')||0)}catch(e){online=false;try{db=JSON.parse(localStorage.getItem('shkola_online_v3'))||blank()}catch(_){db=blank()}}if(!db.users)db=blank();if(!Array.isArray(db.teacherAssignments))db.teacherAssignments=[];$('#firstAdmin').classList.toggle('hidden',db.users.length>0);showSync()}
function save(){localStorage.setItem('shkola_online_v3',JSON.stringify(db));if(!online)return;clearTimeout(pushTimer);pushTimer=setTimeout(push,300)}
async function push(){const base=await apiBase();try{const r=await fetch(base+'/api/db',{method:'PUT',headers:{'Content-Type':'application/json'},body:JSON.stringify(db)});if(!r.ok)throw 0;online=true;rev=+(r.headers.get('X-Rev')||rev)}catch(e){online=false}showSync()}
async function poll(){const busy=$('#modalRoot').innerHTML!==''||['INPUT','TEXTAREA','SELECT'].includes(document.activeElement?.tagName);if(online&&!busy){const base=await apiBase();try{const r=await fetch(base+'/api/rev',{cache:'no-store'});if(r.ok){const v=+(await r.text());if(v>rev){rev=v;await load();renderPage()}}}catch(e){online=false;showSync()}}setTimeout(poll,3000)}
function toast(s){$('#toastRoot').innerHTML=`<div class="toast">${esc(s)}</div>`;setTimeout(()=>$('#toastRoot').innerHTML='',2600)}
function esc(s){return String(s??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]))}
function initials(s){return String(s||'?').split(/\s+/).slice(0,2).map(x=>x[0]||'').join('').toUpperCase()}
function users(role){return db.users.filter(u=>!role||u.role===role)}
function students(){return users('student')}
function className(id){return db.classes.find(c=>c.id===id)?.name||'—'}
function subjectName(id){return db.subjects.find(s=>s.id===id)?.name||'Предмет'}
function byId(id){return db.users.find(u=>u.id===id)}
function teacherAssignments(tid){return (db.teacherAssignments||[]).filter(a=>a.teacherId===tid)}
function assignmentExists(tid,cid,sid){return (db.teacherAssignments||[]).some(a=>a.teacherId===tid&&a.classId===cid&&a.subjectId===sid)}
function teacherCanTeach(tid,cid,sid){return assignmentExists(tid,cid,sid)}
function teacherClassIds(){return [...new Set(teacherAssignments(current.id).map(a=>a.classId))]}
function teacherSubjectIds(){return [...new Set(teacherAssignments(current.id).map(a=>a.subjectId))]}
function id(){return Math.random().toString(36).slice(2,10)}
function enter(u){current=u;$('#login').classList.add('hidden');$('#app').classList.remove('hidden');$('#userName').textContent=u.name;$('#userRole').textContent=roles[u.role];$('#userAvatar').textContent=initials(u.name);$('#todayLabel').textContent=new Date().toLocaleDateString('ru-RU',{weekday:'short',day:'numeric',month:'long'});renderNav();go('home')}
function logout(){current=null;$('#app').classList.add('hidden');$('#login').classList.remove('hidden');$('#loginPass').value=''}
function renderNav(){let items=navByRole[current.role]||[];$('#sidebar').innerHTML='<div class="side-label">Рабочее пространство</div>'+items.map(([p,n,i])=>`<button class="nav ${page===p?'active':''}" onclick="go('${p}')"><span class="ico">${i}</span>${n}</button>`).join('')+`<div class="side-bottom">Учебный год: ${esc(db.activeYear)}<br>Данные синхронизированы с приложением</div>`}
function go(p){page=p;renderNav();renderPage()}
function head(kicker,title,desc,actions=''){return `<div class="page-head"><div><div class="eyebrow">${kicker}</div><h1>${title}</h1><p>${desc}</p></div><div class="head-actions">${actions}</div></div>`}
function stat(label,value,note,icon){return `<div class="stat"><div class="stat-top"><span>${label}</span><span class="stat-icon">${icon}</span></div><strong>${value}</strong><small>${note}</small></div>`}
function card(title,body,extra=''){return `<section class="card"><div class="card-head"><h3>${title}</h3>${extra}</div>${body}</section>`}
function renderPage(){let fn={home:homePage,journal:journalPage,diary:diaryPage,schedule:schedulePage,tasks:tasksPage,attendance:attendancePage,news:newsPage,users:usersPage,classes:classesPage,assignments:assignmentsPage,subjects:subjectsPage,rooms:roomsPage,reports:reportsPage,data:dataPage}[page]||homePage;$('#main').innerHTML=fn()}
function homePage(){
 let r=current.role, todayLessons=db.lessons.filter(l=>l.date===today()), avg=averageFor(r==='student'?current.id:null);
 let desc=({student:'Всё важное для учёбы — в одном месте.',parent:'Успеваемость, расписание и задания ребёнка.',teacher:'Журнал, уроки и задания на текущую неделю.',head:'Оперативная картина учебного процесса.',director:'Ключевые показатели школы и управление.',admin:'Настройка структуры и пользователей портала.'})[r];
 let announcements=db.news.slice().sort((a,b)=>b.created.localeCompare(a.created)).slice(0,4);
 let tasks=db.tasks.slice().sort((a,b)=>(a.due||'').localeCompare(b.due||'')).slice(0,4);
 let content=`<div class="grid stats">${stat('Учащихся',students().length,'в базе портала','♙')}${stat('Классов',db.classes.length,'создано администратором','▦')}${stat('Записей в журнале',db.grades.length,'оценки и отметки','▤')}${stat(r==='student'?'Мой средний балл':'Средний балл',r==='student'?avg.toFixed(2):overallAvg().toFixed(2),'по внесённым оценкам','★')}</div>
 <div class="grid two">${card(r==='student'?'Ближайшие уроки':'Занятия сегодня',todayLessons.length?todayLessons.slice(0,5).map(l=>`<div class="list-row"><div class="list-icon">▦</div><div><b>${esc(subjectName(l.subjectId))} · ${esc(className(l.classId))}</b><small>${esc(l.time||'Время не указано')} · ${esc(l.room||'Кабинет не указан')}</small></div></div>`).join(''):'<div class="empty"><b>На сегодня уроки не добавлены</b>Расписание появится здесь после настройки.</div>')}
 ${card('Объявления',announcements.length?announcements.map(n=>`<div class="list-row"><div class="list-icon">◉</div><div><b>${esc(n.title)}</b><small>${esc(n.body).slice(0,100)} · ${fmt(n.created)}</small></div></div>`).join(''):'<div class="empty"><b>Пока нет объявлений</b>Новые сообщения школы будут здесь.</div>')}</div>
 <div class="grid two">${card('Домашние задания',tasks.length?tasks.map(t=>`<div class="list-row"><div class="list-icon">✎</div><div><b>${esc(t.title)}</b><small>${esc(subjectName(t.subjectId))} · срок: ${fmt(t.due)||'не указан'}</small></div></div>`).join(''):'<div class="empty">Задания пока не опубликованы.</div>')}
 ${card('Быстрые действия',`<div class="list"><button class="nav" onclick="go('journal')">▤ Открыть электронный журнал</button><button class="nav" onclick="go('schedule')">▦ Посмотреть расписание</button><button class="nav" onclick="go('tasks')">✎ Перейти к заданиям</button>${r==='admin'?'<button class="nav" onclick="go(\'users\')">♙ Управление аккаунтами</button>':''}</div>`)}</div>`;
 return head('Главная','Здравствуйте, '+esc(current.name.split(' ')[0])+'! ',desc)+content;
}
function averageFor(studentId){let a=db.grades.filter(g=>(!studentId||g.studentId===studentId)&&g.value>=2&&g.value<=5).map(g=>+g.value);return a.length?a.reduce((x,y)=>x+y,0)/a.length:0}
function overallAvg(){return averageFor(null)}
function journalDates(){
 let dates=[...new Set([...db.grades.map(g=>g.date),...db.lessons.map(l=>l.date)].filter(Boolean))].sort();
 if(!dates.length){for(let i=4;i>=0;i--){let d=new Date();d.setDate(d.getDate()-i);dates.push(d.getFullYear()+'-'+String(d.getMonth()+1).padStart(2,'0')+'-'+String(d.getDate()).padStart(2,'0'))}}
 let limit=journalPeriod==='all'?60:journalPeriod==='month'?30:7;
 return dates.slice(-limit);
}
function journalPage(){
 let allowed= current.role==='teacher'?teacherAssignments(current.id):null;let classIds=allowed?[...new Set(allowed.map(a=>a.classId))]:db.classes.map(c=>c.id);let subjectIds=allowed?[...new Set(allowed.map(a=>a.subjectId))]:db.subjects.map(s=>s.id);
 let studs=students().filter(s=>classIds.includes(s.classId)&&(journalClass==='all'||s.classId===journalClass)), dates=journalDates();
 let subs=db.subjects.filter(s=>subjectIds.includes(s.id)&&(journalSubject==='all'||s.id===journalSubject));
 let rows=studs.map(s=>{let cells=dates.map(d=>{
  let gs=db.grades.filter(g=>g.studentId===s.id&&g.date===d&&subs.some(x=>x.id===g.subjectId)).sort((a,b)=>String(a.subjectId).localeCompare(String(b.subjectId)));
  let marks=gs.map(g=>`<button class="grade g${esc(g.value)}" title="${esc(subjectName(g.subjectId))}${g.kind?' · '+esc(g.kind):''}: ${esc(g.comment||'')}" onclick="editGrade('${g.id}')">${esc(g.value)}</button>`).join('');
  return `<td><div class="grade-stack">${marks}<button class="grade-add" title="Добавить ещё одну оценку за этот день" onclick="newGrade('${s.id}','${d}')">+</button></div></td>`;
 }).join('');return `<tr><td><div class="student-cell"><span class="mini-avatar">${initials(s.name)}</span><span><b>${esc(s.name)}</b><small class="small-muted" style="display:block">${esc(className(s.classId))}</small></span></div></td>${cells}<td><b>${averageFor(s.id)?averageFor(s.id).toFixed(2):'—'}</b></td></tr>`}).join('');
 let canEdit=['teacher','head','director','admin'].includes(current.role);if(current.role==='teacher'&&!allowed.length)canEdit=false;
 let toolbar=`<div class="toolbar"><select onchange="journalClass=this.value;renderPage()"><option value="all">Все классы</option>${db.classes.filter(c=>classIds.includes(c.id)).map(c=>`<option value="${c.id}" ${journalClass===c.id?'selected':''}>${esc(c.name)}</option>`).join('')}</select><select onchange="journalSubject=this.value;renderPage()"><option value="all">Все предметы</option>${db.subjects.filter(s=>subjectIds.includes(s.id)).map(s=>`<option value="${s.id}" ${journalSubject===s.id?'selected':''}>${esc(s.name)}</option>`).join('')}</select><select onchange="journalPeriod=this.value;renderPage()"><option value="week" ${journalPeriod==='week'?'selected':''}>Последние 7 дат</option><option value="month" ${journalPeriod==='month'?'selected':''}>Последние 30 дат</option><option value="all" ${journalPeriod==='all'?'selected':''}>Все даты (до 60)</option></select><span class="small-muted">${studs.length} учеников · ${dates.length} дат</span></div>`;
 let table=`<div class="table-wrap"><table><thead><tr><th style="min-width:210px">Ученик</th>${dates.map(d=>`<th>${fmt(d)}</th>`).join('')}<th>Средний</th></tr></thead><tbody>${rows||`<tr><td colspan="${dates.length+2}"><div class="empty"><b>Нет учеников для отображения</b>Добавьте учеников и классы в разделе управления.</div></td></tr>`}</tbody></table></div>`;
 return head('Образовательный процесс','Электронный журнал','Несколько оценок за один день, даты уроков и средний балл.',canEdit?`<button class="btn" onclick="newGrade()">＋ Добавить оценку</button><button class="btn secondary" onclick="exportGrades()">Экспорт CSV</button>`:`<button class="btn secondary" onclick="exportGrades()">Экспорт CSV</button>`)+card('Журнал успеваемости',toolbar+table,`<span class="pill green">${db.grades.length} оценок</span>`)+`<div class="small-muted">В одной ячейке может быть несколько оценок за день. Нажмите на оценку, чтобы изменить её, или на «+», чтобы добавить ещё одну. Даты берутся и из расписания уроков, поэтому не исчезают при редактировании оценок.</div>`;
}
function newGrade(studentId='',date=''){if(!['teacher','head','director','admin'].includes(current.role))return toast('Нет прав на изменение журнала');gradeModal({studentId,date})}
function editGrade(gid){let g=db.grades.find(x=>x.id===gid);if(!g)return;gradeModal(g)}
function gradeModal(g={}){let editing=!!g.id;$('#modalRoot').innerHTML=`<div class="modal-back" onclick="if(event.target===this)closeModal()"><div class="modal"><h3>${editing?'Изменить оценку':'Новая запись в журнал'}</h3><div class="form-grid"><div class="field"><label>Ученик</label><select id="gStudent">${students().filter(s=>current.role!=='teacher'||teacherClassIds().includes(s.classId)).map(s=>`<option value="${s.id}" ${g.studentId===s.id?'selected':''}>${esc(s.name)} · ${esc(className(s.classId))}</option>`).join('')}</select></div><div class="field"><label>Предмет</label><select id="gSubject">${db.subjects.filter(s=>current.role!=='teacher'||teacherSubjectIds().includes(s.id)).map(s=>`<option value="${s.id}" ${g.subjectId===s.id?'selected':''}>${esc(s.name)}</option>`).join('')}</select></div><div class="field"><label>Дата</label><input id="gDate" type="date" value="${g.date||today()}"></div><div class="field"><label>Оценка</label><select id="gValue">${[5,4,3,2,'Н','ЗЧ'].map(v=>`<option ${String(g.value)===String(v)?'selected':''}>${v}</option>`).join('')}</select></div><div class="field"><label>Вид работы</label><select id="gKind">${['Устный ответ','Самостоятельная','Контрольная','Домашняя работа','Практическая','Тест','Другое'].map(v=>`<option ${String(g.kind||'')===v?'selected':''}>${v}</option>`).join('')}</select></div></div><div class="field"><label>Комментарий / тема урока</label><input id="gComment" value="${esc(g.comment||'')}" placeholder="Например: § 12, упражнения 3–5"></div><div class="modal-foot"><button class="btn ghost" onclick="closeModal()">Отмена</button>${editing?`<button class="btn danger" onclick="deleteGrade('${g.id}')">Удалить</button>`:''}<button class="btn" onclick="saveGrade('${g.id||''}')">Сохранить</button></div></div></div>`}
function closeModal(){$('#modalRoot').innerHTML=''}
function saveGrade(gid){let value=$('#gValue').value;let obj={id:gid||id(),studentId:$('#gStudent').value,subjectId:$('#gSubject').value,date:$('#gDate').value,value,kind:$('#gKind').value,comment:$('#gComment').value};if(!obj.studentId||!obj.subjectId||!obj.date)return toast('Заполните обязательные поля');let student=byId(obj.studentId);if(current.role==='teacher'&&(!student||!teacherCanTeach(current.id,student.classId,obj.subjectId)))return toast('У вас нет назначения на этот класс и предмет');let i=db.grades.findIndex(g=>g.id===gid);if(i>=0)db.grades[i]=obj;else db.grades.push(obj);save();closeModal();renderPage();toast('Запись сохранена')}
function deleteGrade(gid){if(!confirm('Удалить оценку?'))return;db.grades=db.grades.filter(g=>g.id!==gid);save();closeModal();renderPage();toast('Оценка удалена')}
function diaryPage(){let kids=current.role==='parent'?students().filter(s=>s.parentId===current.id):[current];if(current.role==='parent'&&!kids.length)kids=students();let s=kids.find(k=>k.id===current.diaryKid)||kids[0];if(!s)return head('Дневник','Мой дневник','Оценки, средний балл и домашние задания.')+`<div class="empty card"><b>Профиль ученика пока не привязан</b>Обратитесь к администратору школы.</div>`;let gs=db.grades.filter(g=>g.studentId===s.id).sort((a,b)=>b.date.localeCompare(a.date));let rows=gs.map(g=>`<tr><td>${fmt(g.date)}</td><td>${esc(subjectName(g.subjectId))}</td><td><span class="grade ${'g'+g.value}">${esc(g.value)}</span></td><td>${esc(g.kind||'—')}${g.comment?' · '+esc(g.comment):''}</td></tr>`).join('');return head('Личный кабинет','Дневник ученика',`Успеваемость и учебные результаты: ${esc(s.name)}.`)+(kids.length>1?`<div class="toolbar"><select onchange="current.diaryKid=this.value;renderPage()">${kids.map(k=>`<option value="${k.id}" ${s.id===k.id?'selected':''}>${esc(k.name)}</option>`).join('')}</select></div>`:'')+`<div class="grid stats">${stat('Средний балл',averageFor(s.id).toFixed(2),'по всем предметам','★')}${stat('Оценок',gs.length,'в электронном журнале','▤')}${stat('Домашних заданий',db.tasks.length,'опубликовано','✎')}${stat('Класс',esc(className(s.classId)),'текущий класс','▦')}</div>`+card('Последние оценки',`<div class="table-wrap"><table><thead><tr><th>Дата</th><th>Предмет</th><th>Оценка</th><th>Вид работы / комментарий</th></tr></thead><tbody>${rows||'<tr><td colspan="4"><div class="empty">Оценок пока нет.</div></td></tr>'}</tbody></table></div>`)}
function schedulePage(){let lessons=db.lessons.filter(l=>current.role!=='teacher'||l.teacherId===current.id).slice().sort((a,b)=>(a.date+a.time).localeCompare(b.date+b.time));let rows=lessons.map(l=>`<div class="day-card"><div class="day-time">${esc(l.time||'—')}</div><div><b>${esc(subjectName(l.subjectId))} · ${esc(className(l.classId))}</b><small>${fmt(l.date)} · ${esc(l.room||'Кабинет не указан')} · ${esc(byId(l.teacherId)?.name||'')}</small>${l.topic?`<small>${esc(l.topic)}</small>`:''}</div>${['admin','head','director','teacher'].includes(current.role)?`<button class="btn ghost small" onclick="deleteLesson('${l.id}')">Удалить</button>`:''}</div>`).join('');return head('Организация обучения','Расписание','Уроки, даты, кабинеты и темы.', ['admin','head','director','teacher'].includes(current.role)?'<button class="btn" onclick="lessonModal()">＋ Добавить урок</button>':'')+card('Учебные занятия',rows||'<div class="empty"><b>Расписание пока пустое</b>Добавьте уроки в режиме администратора или учителя.</div>')}
function lessonModal(){if(!db.classes.length||!db.subjects.length)return toast('Сначала создайте класс и предмет');let pairs=current.role==='teacher'?teacherAssignments(current.id):db.teacherAssignments;if(current.role==='teacher'&&!pairs.length)return toast('Администратор ещё не назначил вам предметы и классы');let first=pairs[0]||{};let cls=current.role==='teacher'?db.classes.filter(c=>pairs.some(a=>a.classId===c.id)):db.classes;let subs=current.role==='teacher'?db.subjects.filter(s=>pairs.some(a=>a.subjectId===s.id)):db.subjects;$('#modalRoot').innerHTML=`<div class="modal-back" onclick="if(event.target===this)closeModal()"><div class="modal"><h3>Добавить урок</h3><div class="form-grid"><div class="field"><label>Класс</label><select id="lClass" onchange="updateLessonTeachers()">${cls.map(c=>`<option value="${c.id}" ${c.id===(first.classId||cls[0]?.id)?'selected':''}>${esc(c.name)}</option>`).join('')}</select></div><div class="field"><label>Предмет</label><select id="lSubject" onchange="updateLessonTeachers()">${subs.map(s=>`<option value="${s.id}" ${s.id===(first.subjectId||subs[0]?.id)?'selected':''}>${esc(s.name)}</option>`).join('')}</select></div><div class="field"><label>Дата</label><input type="date" id="lDate" value="${today()}"></div><div class="field"><label>Время</label><input id="lTime" type="time" value="09:00"></div><div class="field"><label>Кабинет</label><select id="lRoom"><option value="">Не указан</option>${db.rooms.map(r=>`<option>${esc(r.name)}</option>`).join('')}</select></div><div class="field"><label>Учитель</label><select id="lTeacher">${users('teacher').filter(t=>current.role==='teacher'?t.id===current.id:assignmentExists(t.id,first.classId||cls[0]?.id,first.subjectId||subs[0]?.id)).map(t=>`<option value="${t.id}">${esc(t.name)}</option>`).join('')}</select></div></div><div class="field"><label>Тема урока</label><input id="lTopic" placeholder="Тема"></div><div class="modal-foot"><button class="btn ghost" onclick="closeModal()">Отмена</button><button class="btn" onclick="saveLesson()">Сохранить</button></div></div></div>`;if(current.role!=='teacher')updateLessonTeachers()}
function updateLessonTeachers(){let c=$('#lClass')?.value,s=$('#lSubject')?.value;if(!c||!s)return;let ts=users('teacher').filter(t=>assignmentExists(t.id,c,s));if(current.role==='teacher')ts=ts.filter(t=>t.id===current.id);$('#lTeacher').innerHTML=ts.map(t=>`<option value="${t.id}">${esc(t.name)}</option>`).join('');if(!ts.length)$('#lTeacher').innerHTML='<option value="">Нет назначенного учителя</option>'}
function saveLesson(){let l={id:id(),classId:$('#lClass').value,subjectId:$('#lSubject').value,date:$('#lDate').value,time:$('#lTime').value,room:$('#lRoom').value,teacherId:$('#lTeacher').value,topic:$('#lTopic').value};if(!l.teacherId||!teacherCanTeach(l.teacherId,l.classId,l.subjectId))return toast('Сначала назначьте учителя на этот класс и предмет');let conflict=db.lessons.some(x=>x.date===l.date&&x.time===l.time&&(x.room&&x.room===l.room||x.teacherId&&x.teacherId===l.teacherId));if(conflict&&!confirm('Обнаружено совпадение по кабинету или учителю. Всё равно сохранить?'))return;db.lessons.push(l);save();closeModal();renderPage();toast('Урок добавлен')}
function deleteLesson(x){if(!confirm('Удалить урок?'))return;db.lessons=db.lessons.filter(l=>l.id!==x);save();renderPage()}
function tasksPage(){let list=db.tasks.filter(t=>current.role!=='teacher'||assignmentExists(current.id,t.classId,t.subjectId)).slice().sort((a,b)=>(a.due||'').localeCompare(b.due||''));return head('Учебный процесс','Домашние задания','Публикация и просмотр заданий по предметам.', ['teacher','admin','head'].includes(current.role)?'<button class="btn" onclick="taskModal()">＋ Создать задание</button>':'')+card('Задания',list.length?list.map(t=>`<div class="list-row"><div class="list-icon">✎</div><div style="flex:1"><b>${esc(t.title)}</b><small>${esc(subjectName(t.subjectId))} · ${esc(className(t.classId))} · срок: ${fmt(t.due)||'не указан'}</small><div style="margin-top:5px">${esc(t.body)}</div></div><span class="pill ${t.due&&t.due<today()?'red':'green'}">${t.due&&t.due<today()?'Срок прошёл':'Опубликовано'}</span></div>`).join(''):'<div class="empty"><b>Заданий пока нет</b>Здесь появятся задания учителей.</div>')}
function taskModal(){if(!db.subjects.length||!db.classes.length)return toast('Сначала добавьте предметы и классы');let pairs=current.role==='teacher'?teacherAssignments(current.id):null;if(current.role==='teacher'&&!pairs.length)return toast('Администратор ещё не назначил вам предметы и классы');let cls=pairs?db.classes.filter(c=>pairs.some(a=>a.classId===c.id)):db.classes,subs=pairs?db.subjects.filter(s=>pairs.some(a=>a.subjectId===s.id)):db.subjects;$('#modalRoot').innerHTML=`<div class="modal-back" onclick="if(event.target===this)closeModal()"><div class="modal"><h3>Новое домашнее задание</h3><div class="field"><label>Название</label><input id="tTitle"></div><div class="form-grid"><div class="field"><label>Предмет</label><select id="tSubject">${subs.map(s=>`<option value="${s.id}">${esc(s.name)}</option>`).join('')}</select></div><div class="field"><label>Класс</label><select id="tClass">${cls.map(c=>`<option value="${c.id}">${esc(c.name)}</option>`).join('')}</select></div></div><div class="field"><label>Описание задания</label><textarea id="tBody" rows="3"></textarea></div><div class="field"><label>Срок выполнения</label><input id="tDue" type="date"></div><div class="modal-foot"><button class="btn ghost" onclick="closeModal()">Отмена</button><button class="btn" onclick="saveTask()">Опубликовать</button></div></div></div>`}
function saveTask(){if(!$('#tTitle').value.trim())return toast('Введите название задания');if(current.role==='teacher'&&!assignmentExists(current.id,$('#tClass').value,$('#tSubject').value))return toast('У вас нет назначения на этот класс и предмет');db.tasks.push({id:id(),title:$('#tTitle').value,subjectId:$('#tSubject').value,classId:$('#tClass').value,body:$('#tBody').value,due:$('#tDue').value,created:today()});save();closeModal();renderPage();toast('Задание опубликовано')}
function attendancePage(){let date=window.attDate||today(), cls=window.attClass||'all',ss=students().filter(s=>cls==='all'||s.classId===cls);let rows=ss.map(s=>{let a=db.attendance.find(x=>x.studentId===s.id&&x.date===date);return `<tr><td>${esc(s.name)}</td><td>${esc(className(s.classId))}</td><td><div class="attendance">${[['present','Был'],['absent','Нет'],['late','Опоздал'],['excused','Уваж.']].map(([v,n])=>`<button class="att ${a?.status===v?'active':''}" onclick="setAttendance('${s.id}','${date}','${v}')">${n}</button>`).join('')}</div></td></tr>`}).join('');return head('Контроль посещаемости','Посещаемость','Отметки о присутствии по каждому ученику.')+card('Учёт посещаемости',`<div class="toolbar"><input type="date" value="${date}" onchange="window.attDate=this.value;renderPage()"><select onchange="window.attClass=this.value;renderPage()"><option value="all">Все классы</option>${db.classes.map(c=>`<option value="${c.id}" ${cls===c.id?'selected':''}>${esc(c.name)}</option>`).join('')}</select><button class="btn secondary small" onclick="exportAttendance()">Экспорт CSV</button></div><div class="table-wrap"><table><thead><tr><th>Ученик</th><th>Класс</th><th>Статус</th></tr></thead><tbody>${rows||'<tr><td colspan="3"><div class="empty">Нет учеников.</div></td></tr>'}</tbody></table></div>`)}
function setAttendance(s,d,status){let a=db.attendance.find(x=>x.studentId===s&&x.date===d);if(a)a.status=status;else db.attendance.push({id:id(),studentId:s,date:d,status});save();renderPage()}
function newsPage(){let items=db.news.slice().sort((a,b)=>b.created.localeCompare(a.created));return head('Коммуникации','Объявления школы','Новости, важные сообщения и организационная информация.',['admin','head','director','teacher'].includes(current.role)?'<button class="btn" onclick="newsModal()">＋ Новое объявление</button>':'')+card('Лента объявлений',items.length?items.map(n=>`<div class="list-row"><div class="list-icon">◉</div><div style="flex:1"><b>${esc(n.title)}</b><small>${fmt(n.created)} · ${esc(roles[n.authorRole]||'Школа')}</small><div style="margin-top:6px">${esc(n.body)}</div></div></div>`).join(''):'<div class="empty"><b>Объявлений пока нет</b>Школьные новости появятся в этой ленте.</div>')}
function newsModal(){$('#modalRoot').innerHTML=`<div class="modal-back" onclick="if(event.target===this)closeModal()"><div class="modal"><h3>Новое объявление</h3><div class="field"><label>Заголовок</label><input id="nTitle"></div><div class="field"><label>Текст</label><textarea id="nBody" rows="4"></textarea></div><div class="modal-foot"><button class="btn ghost" onclick="closeModal()">Отмена</button><button class="btn" onclick="saveNews()">Опубликовать</button></div></div></div>`}
function saveNews(){if(!$('#nTitle').value.trim()||!$('#nBody').value.trim())return toast('Заполните заголовок и текст');db.news.push({id:id(),title:$('#nTitle').value,body:$('#nBody').value,created:today(),authorRole:current.role});save();closeModal();renderPage();toast('Объявление опубликовано')}
function usersPage(){let rows=db.users.map(u=>`<tr><td><div class="student-cell"><span class="mini-avatar">${initials(u.name)}</span><b>${esc(u.name)}</b></div></td><td>${esc(roles[u.role])}</td><td>${esc(u.login)}</td><td>${esc(className(u.classId))}</td><td><button class="btn ghost small" onclick="deleteUser('${u.id}')">Удалить</button></td></tr>`).join('');return head('Администрирование','Пользователи','Создание и управление учётными записями всех ролей.','<button class="btn" onclick="userModal()">＋ Добавить пользователя</button>')+card('Учётные записи',`<div class="table-wrap"><table><thead><tr><th>ФИО</th><th>Роль</th><th>Логин</th><th>Класс</th><th></th></tr></thead><tbody>${rows||'<tr><td colspan="5"><div class="empty">Пользователей пока нет.</div></td></tr>'}</tbody></table></div>`)}
function userModal(){let rolesOptions=Object.entries(roles).map(([v,n])=>`<option value="${v}">${n}</option>`).join('');$('#modalRoot').innerHTML=`<div class="modal-back" onclick="if(event.target===this)closeModal()"><div class="modal"><h3>Новый пользователь</h3><div class="field"><label>ФИО</label><input id="uName"></div><div class="form-grid"><div class="field"><label>Роль</label><select id="uRole" onchange="$('#uClassWrap').classList.toggle('hidden',!['student','parent'].includes(this.value))">${rolesOptions}</select></div><div class="field"><label>Логин</label><input id="uLogin"></div><div class="field"><label>Пароль</label><input id="uPass" type="password"></div><div class="field" id="uClassWrap"><label>Класс (для ученика)</label><select id="uClass"><option value="">Не выбран</option>${db.classes.map(c=>`<option value="${c.id}">${esc(c.name)}</option>`).join('')}</select></div></div><div class="field"><label>Родитель (необязательно, для ученика)</label><select id="uParent"><option value="">Не привязан</option>${users('parent').map(p=>`<option value="${p.id}">${esc(p.name)}</option>`).join('')}</select></div><div class="modal-foot"><button class="btn ghost" onclick="closeModal()">Отмена</button><button class="btn" onclick="saveUser()">Создать аккаунт</button></div></div></div>`}
function saveUser(){let name=$('#uName').value.trim(),login=$('#uLogin').value.trim(),pass=$('#uPass').value,role=$('#uRole').value;if(!name||!login||!pass)return toast('Заполните ФИО, логин и пароль');if(db.users.some(u=>u.login===login))return toast('Такой логин уже существует');db.users.push({id:id(),name,login,pass,role,classId:$('#uClass').value,parentId:$('#uParent').value});save();closeModal();renderPage();toast('Пользователь создан')}
function deleteUser(uid){if(byId(uid)?.role==='admin'&&users('admin').length===1)return toast('Нельзя удалить последнего администратора');if(!confirm('Удалить пользователя и его связанные оценки/отметки?'))return;db.users=db.users.filter(u=>u.id!==uid);db.grades=db.grades.filter(g=>g.studentId!==uid);db.attendance=db.attendance.filter(a=>a.studentId!==uid);save();renderPage()}
function classesPage(){let rows=db.classes.map(c=>{let t=byId(c.teacherId);let teacher=t?.name||c.teacher||'—';return `<tr><td><b>${esc(c.name)}</b></td><td>${students().filter(s=>s.classId===c.id).length}</td><td>${esc(teacher)}</td><td><div class="actions"><button class="btn secondary small" onclick="classTeacherModal('${c.id}')">${c.teacherId||c.teacher?'Изменить':'Назначить'}</button>${c.teacherId||c.teacher?`<button class="btn ghost small" onclick="clearClassTeacher('${c.id}')">Снять</button>`:''}<button class="btn ghost small" onclick="deleteClass('${c.id}')">Удалить</button></div></td></tr>`}).join('');return head('Структура школы','Классы','Список классов и классных руководителей.','<button class="btn" onclick="simpleModal(\'class\')">＋ Добавить класс</button>')+card('Учебные классы',`<div class="table-wrap"><table><thead><tr><th>Класс</th><th>Учеников</th><th>Классный руководитель</th><th>Действия</th></tr></thead><tbody>${rows||'<tr><td colspan="4"><div class="empty">Классы не созданы.</div></td></tr>'}</tbody></table></div>`)}
function classTeacherModal(cid){let c=db.classes.find(x=>x.id===cid);if(!c)return;let ts=users('teacher');if(!ts.length)return toast('Сначала создайте пользователя с ролью «Учитель»');$('#modalRoot').innerHTML=`<div class="modal-back" onclick="if(event.target===this)closeModal()"><div class="modal"><h3>Классный руководитель · ${esc(c.name)}</h3><div class="field"><label>Выберите учителя</label><select id="classTeacherSelect"><option value="">Не назначен</option>${ts.map(t=>`<option value="${t.id}" ${c.teacherId===t.id?'selected':''}>${esc(t.name)} · ${esc(t.login)}</option>`).join('')}</select></div><div class="modal-foot"><button class="btn ghost" onclick="closeModal()">Отмена</button><button class="btn" onclick="saveClassTeacher('${cid}')">Сохранить</button></div></div></div>`}
function saveClassTeacher(cid){let c=db.classes.find(x=>x.id===cid);if(!c)return;let tid=$('#classTeacherSelect').value;c.teacherId=tid;c.teacher=tid?(byId(tid)?.name||''):'';save();closeModal();renderPage();toast(tid?'Классный руководитель назначен':'Назначение снято')}
function clearClassTeacher(cid){let c=db.classes.find(x=>x.id===cid);if(!c)return;if(!confirm('Снять классного руководителя с класса '+c.name+'?'))return;c.teacherId='';c.teacher='';save();renderPage();toast('Классный руководитель снят')}
function assignmentsPage(){let rows=(db.teacherAssignments||[]).map(a=>`<tr><td>${esc(byId(a.teacherId)?.name||'Учитель удалён')}</td><td>${esc(className(a.classId))}</td><td>${esc(subjectName(a.subjectId))}</td><td><button class="btn ghost small" onclick="removeAssignment('${a.id}')">Удалить</button></td></tr>`).join('');return head('Учебная нагрузка','Назначение предметов','Связка «учитель + класс + предмет». Учитель видит только назначенные ему классы и дисциплины.','<button class="btn" onclick="assignmentModal()">＋ Назначить предмет</button>')+card('Текущие назначения',`<div class="table-wrap"><table><thead><tr><th>Учитель</th><th>Класс</th><th>Предмет</th><th></th></tr></thead><tbody>${rows||'<tr><td colspan="4"><div class="empty">Назначений пока нет. Создайте первое назначение.</div></td></tr>'}</tbody></table></div>`)+`<div class="notice">Один учитель может вести один предмет в нескольких классах, но это должны быть отдельные назначения. Назначение классного руководителя само по себе не даёт право вести все предметы класса.</div>`}
function assignmentModal(){let ts=users('teacher');if(!ts.length||!db.classes.length||!db.subjects.length)return toast('Сначала создайте учителей, классы и предметы');$('#modalRoot').innerHTML=`<div class="modal-back" onclick="if(event.target===this)closeModal()"><div class="modal"><h3>Назначить учителя на предмет</h3><div class="field"><label>Учитель-предметник</label><select id="aTeacher">${ts.map(t=>`<option value="${t.id}">${esc(t.name)}</option>`).join('')}</select></div><div class="field"><label>Класс</label><select id="aClass">${db.classes.map(c=>`<option value="${c.id}">${esc(c.name)}</option>`).join('')}</select></div><div class="field"><label>Предмет</label><select id="aSubject">${db.subjects.map(s=>`<option value="${s.id}">${esc(s.name)}</option>`).join('')}</select></div><div class="modal-foot"><button class="btn ghost" onclick="closeModal()">Отмена</button><button class="btn" onclick="saveAssignment()">Сохранить назначение</button></div></div></div>`}
function saveAssignment(){let teacherId=$('#aTeacher').value,classId=$('#aClass').value,subjectId=$('#aSubject').value;if((db.teacherAssignments||[]).some(a=>a.teacherId===teacherId&&a.classId===classId&&a.subjectId===subjectId))return toast('Такое назначение уже существует');db.teacherAssignments.push({id:id(),teacherId,classId,subjectId});save();closeModal();renderPage();toast('Предмет назначен учителю')}
function removeAssignment(aid){if(!confirm('Удалить назначение?'))return;db.teacherAssignments=db.teacherAssignments.filter(a=>a.id!==aid);save();renderPage();toast('Назначение удалено')}
function subjectsPage(){let rows=db.subjects.map(s=>`<tr><td>${esc(s.name)}</td><td>${esc(s.short||'—')}</td><td><button class="btn ghost small" onclick="deleteSimple('subjects','${s.id}')">Удалить</button></td></tr>`).join('');return head('Структура школы','Предметы','Справочник учебных дисциплин.','<button class="btn" onclick="simpleModal(\'subject\')">＋ Добавить предмет</button>')+card('Учебные предметы',`<div class="table-wrap"><table><thead><tr><th>Название</th><th>Кратко</th><th></th></tr></thead><tbody>${rows||'<tr><td colspan="3"><div class="empty">Предметы не добавлены.</div></td></tr>'}</tbody></table></div>`)}
function roomsPage(){let rows=db.rooms.map(s=>`<tr><td>${esc(s.name)}</td><td>${esc(s.kind||'—')}</td><td><button class="btn ghost small" onclick="deleteSimple('rooms','${s.id}')">Удалить</button></td></tr>`).join('');return head('Инфраструктура','Кабинеты','Справочник школьных помещений.','<button class="btn" onclick="simpleModal(\'room\')">＋ Добавить кабинет</button>')+card('Кабинеты',`<div class="table-wrap"><table><thead><tr><th>Номер / название</th><th>Тип</th><th></th></tr></thead><tbody>${rows||'<tr><td colspan="3"><div class="empty">Кабинеты не добавлены.</div></td></tr>'}</tbody></table></div>`)}
function simpleModal(type){let title={class:'Новый класс',subject:'Новый предмет',room:'Новый кабинет'}[type];$('#modalRoot').innerHTML=`<div class="modal-back" onclick="if(event.target===this)closeModal()"><div class="modal"><h3>${title}</h3><div class="field"><label>${type==='class'?'Название класса':type==='subject'?'Название предмета':'Номер / название кабинета'}</label><input id="sName" placeholder="${type==='class'?'Например, 7А':''}"></div>${type==='subject'?'<div class="field"><label>Краткое название</label><input id="sShort"></div>':''}${type==='room'?'<div class="field"><label>Тип помещения</label><input id="sKind" placeholder="Учебный кабинет"></div>':''}<div class="modal-foot"><button class="btn ghost" onclick="closeModal()">Отмена</button><button class="btn" onclick="saveSimple('${type}')">Сохранить</button></div></div></div>`}
function saveSimple(t){let n=$('#sName').value.trim();if(!n)return toast('Введите название');let obj={id:id(),name:n};if(t==='subject')obj.short=$('#sShort').value;if(t==='room')obj.kind=$('#sKind').value;db[{class:'classes',subject:'subjects',room:'rooms'}[t]].push(obj);save();closeModal();renderPage();toast('Запись добавлена')}
function deleteClass(cid){if(students().some(s=>s.classId===cid))return toast('Сначала переведите учеников из этого класса');deleteSimple('classes',cid)}
function deleteSimple(k,x){if(!confirm('Удалить запись?'))return;db[k]=db[k].filter(o=>o.id!==x);save();renderPage()}
function reportsPage(){let total=students().length,withGrades=students().filter(s=>db.grades.some(g=>g.studentId===s.id)).length;return head('Контроль и аналитика','Отчёты и экспорт','Сводные показатели и выгрузка данных школы.')+`<div class="grid stats">${stat('Учащиеся',total,'в системе','♙')}${stat('С оценками',withGrades,'имеют записи в журнале','▤')}${stat('Посещаемость',db.attendance.length,'отметок внесено','✓')}${stat('Задания',db.tasks.length,'опубликовано','✎')}</div>`+card('Экспорт данных',`<div class="list"><div class="list-row"><div class="list-icon">▤</div><div style="flex:1"><b>Электронный журнал</b><small>Оценки, даты, предметы и ученики в CSV.</small></div><button class="btn secondary small" onclick="exportGrades()">Скачать CSV</button></div><div class="list-row"><div class="list-icon">✓</div><div style="flex:1"><b>Посещаемость</b><small>Список отметок о присутствии.</small></div><button class="btn secondary small" onclick="exportAttendance()">Скачать CSV</button></div><div class="list-row"><div class="list-icon">♙</div><div style="flex:1"><b>Пользователи</b><small>Список учётных записей без паролей.</small></div><button class="btn secondary small" onclick="exportUsers()">Скачать CSV</button></div><div class="list-row"><div class="list-icon">⚙</div><div style="flex:1"><b>Резервная копия</b><small>Полная локальная база в JSON.</small></div><button class="btn secondary small" onclick="backup()">Скачать JSON</button></div></div>`)+`<div class="notice">Данные хранятся в общем файле приложения. Регулярно создавайте резервную копию.</div>`}
let importPreview=null;
function dataPage(){return head('Управление данными','Импорт и данные','Загружайте списки, оценки и расписание из CSV или восстанавливайте полную базу из JSON.')+
card('Импорт файла',`<div class="notice">Сначала выберите тип данных и файл. Система покажет предварительный просмотр и проверит строки. Импорт выполняется только после вашего подтверждения.</div>
<div class="form-grid"><div class="field"><label>Что загружаем</label><select id="importType"><option value="json">Полная резервная копия (JSON)</option><option value="students">Ученики (CSV)</option><option value="classes">Классы (CSV)</option><option value="subjects">Предметы (CSV)</option><option value="grades">Оценки (CSV)</option><option value="lessons">Расписание уроков (CSV)</option><option value="attendance">Посещаемость (CSV)</option><option value="tasks">Домашние задания (CSV)</option></select></div><div class="field"><label>Режим загрузки</label><select id="importMode"><option value="merge">Объединить с текущими данными</option><option value="replace">Заменить соответствующий раздел</option></select></div></div>
<div class="field"><label>Файл CSV или JSON</label><input id="importFile" type="file" accept=".csv,.json,application/json,text/csv"></div><div class="form-actions"><button class="btn" onclick="readImportFile()">Проверить и показать данные</button><button class="btn ghost" onclick="downloadTemplate()">Скачать шаблон CSV</button></div><div id="importPreview" style="margin-top:16px"></div>`)+
card('Форматы и подсказки',`<div class="list"><div class="list-row"><div class="list-icon">♙</div><div><b>Ученики</b><small>Колонки: ФИО;Класс;Логин. Класс должен существовать. Для новых аккаунтов задайте пароль позже в разделе пользователей.</small></div></div><div class="list-row"><div class="list-icon">▤</div><div><b>Оценки</b><small>Колонки: Ученик;Предмет;Дата;Оценка;Вид работы;Комментарий. Ученик и предмет должны быть созданы заранее.</small></div></div><div class="list-row"><div class="list-icon">▦</div><div><b>Расписание</b><small>Колонки: Класс;Предмет;Дата;Время;Кабинет;Учитель. Класс и предмет должны существовать заранее.</small></div></div><div class="list-row"><div class="list-icon">⚙</div><div><b>JSON</b><small>Восстанавливает структуру базы из файла резервной копии, созданной этой платформой.</small></div></div></div>`)+
`<div class="notice">Это локальная демонстрационная версия: база лежит на этом компьютере. Не загружайте реальные пароли или чувствительные персональные данные.</div>`}
function parseCSV(text){let first=text.replace(/^\uFEFF/,'').split(/\r?\n/,1)[0]||'',sep=(first.match(/;/g)||[]).length>=(first.match(/,/g)||[]).length?';':',';let rows=[],row=[],cell='',q=false;for(let i=0;i<text.length;i++){let c=text[i];if(c==='"'&&q&&text[i+1]==='"'){cell+='"';i++}else if(c==='"')q=!q;else if(c===sep&&!q){row.push(cell.trim());cell=''}else if((c==='\n'||c==='\r')&&!q){if(c==='\r'&&text[i+1]==='\n')i++;row.push(cell.trim());if(row.some(x=>x!==''))rows.push(row);row=[];cell=''}else cell+=c}row.push(cell.trim());if(row.some(x=>x!==''))rows.push(row);if(rows.length<2)throw Error('В CSV нет строк с данными');let headers=rows.shift().map(h=>h.trim().toLowerCase());return rows.map(r=>Object.fromEntries(headers.map((h,i)=>[h,r[i]||''])))}
function field(o,...names){for(let n of names){let k=Object.keys(o).find(x=>x.toLowerCase()===n.toLowerCase());if(k)return o[k]}return ''}
async function readImportFile(){let f=$('#importFile').files[0],type=$('#importType').value;if(!f)return toast('Сначала выберите файл');try{let raw=await f.text();if(type==='json'){let obj=JSON.parse(raw);let required=['users','classes','subjects','rooms','grades','lessons','tasks','attendance','news'];if(!obj||!required.every(k=>Array.isArray(obj[k]))||!(obj.teacherAssignments===undefined||Array.isArray(obj.teacherAssignments)))throw Error('Файл не похож на резервную копию Школы Онлайн');importPreview={type,raw:obj};$('#importPreview').innerHTML=`<div class="notice"><b>JSON-файл распознан.</b> Пользователей: ${obj.users.length}; классов: ${obj.classes.length}; оценок: ${obj.grades.length}; уроков: ${obj.lessons.length}.</div><button class="btn" onclick="applyImport()">Импортировать базу</button>`;return}
let rows=parseCSV(raw);importPreview={type,rows};let sample=rows.slice(0,6),keys=Object.keys(rows[0]||{});let html=`<div class="notice"><b>Найдено строк: ${rows.length}.</b> Ниже показан предварительный просмотр первых ${sample.length} строк.</div><div class="table-wrap"><table><thead><tr>${keys.map(k=>`<th>${esc(k)}</th>`).join('')}</tr></thead><tbody>${sample.map(r=>`<tr>${keys.map(k=>`<td>${esc(r[k])}</td>`).join('')}</tr>`).join('')}</tbody></table></div><div class="form-actions"><button class="btn" onclick="applyImport()">Подтвердить импорт (${rows.length})</button></div>`;$('#importPreview').innerHTML=html;
}catch(e){importPreview=null;$('#importPreview').innerHTML=`<div class="notice" style="background:#fff0f0;color:#a33">Ошибка: ${esc(e.message)}</div>`}}
function applyImport(){if(!importPreview)return;let mode=$('#importMode').value,type=importPreview.type;if(type==='json'){if(mode==='replace'){if(!confirm('Заменить ВСЮ текущую базу данными из файла? Сначала скачайте резервную копию.'))return;db=importPreview.raw;if(!Array.isArray(db.teacherAssignments))db.teacherAssignments=[]}else{let incoming=importPreview.raw;for(let k of ['users','classes','subjects','rooms','teacherAssignments','grades','lessons','tasks','attendance','news']){let seen=new Set((db[k]||[]).map(x=>x.id));db[k]=[...(db[k]||[]),...(incoming[k]||[]).filter(x=>!seen.has(x.id))]}db.activeYear=incoming.activeYear||db.activeYear;db.years=[...new Set([...(db.years||[]),...(incoming.years||[])])]}save();importPreview=null;renderPage();return toast('Резервная копия импортирована')}
let rows=importPreview.rows,added=0,errors=[];const getClass=n=>db.classes.find(x=>x.name.toLowerCase()===String(n).toLowerCase()),getSubject=n=>db.subjects.find(x=>x.name.toLowerCase()===String(n).toLowerCase()),getStudent=n=>students().find(x=>x.name.toLowerCase()===String(n).toLowerCase());let target={students:'users',classes:'classes',subjects:'subjects',grades:'grades',lessons:'lessons',attendance:'attendance',tasks:'tasks'}[type];if(mode==='replace'&&!confirm('Заменить данные раздела «'+target+'»?'))return;if(mode==='replace'){if(type==='students'){db.users=db.users.filter(u=>u.role!=='student');db.grades=[];db.attendance=[]}else db[target]=[]}
rows.forEach((r,i)=>{try{let o=null;if(type==='classes'){let name=field(r,'Класс','Название','name');if(!name)throw Error('нет названия');o={id:id(),name,teacher:field(r,'Руководитель','Классный руководитель')}}
if(type==='subjects'){let name=field(r,'Предмет','Название','name');if(!name)throw Error('нет названия');o={id:id(),name,short:field(r,'Кратко','Сокращение')}}
if(type==='students'){let name=field(r,'ФИО','Ученик','Имя','name'),cl=field(r,'Класс','class');if(!name)throw Error('нет ФИО');let login=field(r,'Логин','login')||('student_'+id());if(db.users.some(u=>u.login===login))throw Error('логин уже существует');let c=cl?getClass(cl):null;if(cl&&!c)throw Error('класс не найден: '+cl);o={id:id(),name,login,pass:'change-me',role:'student',classId:c?.id||'',parentId:''}}
if(type==='grades'){let st=getStudent(field(r,'Ученик','ФИО')),su=getSubject(field(r,'Предмет')),date=field(r,'Дата','date'),v=field(r,'Оценка','Балл','value');if(!st||!su)throw Error('ученик или предмет не найден');if(!/^\d{4}-\d{2}-\d{2}$/.test(date))throw Error('дата должна быть ГГГГ-ММ-ДД');if(!['2','3','4','5','з','н','н/а'].includes(String(v).toLowerCase()))throw Error('неверная оценка');o={id:id(),studentId:st.id,subjectId:su.id,date,value:v,kind:field(r,'Вид работы','Тип'),comment:field(r,'Комментарий')}}
if(type==='lessons'){let cl=getClass(field(r,'Класс')),su=getSubject(field(r,'Предмет')),date=field(r,'Дата'),time=field(r,'Время');if(!cl||!su)throw Error('класс или предмет не найден');if(!/^\d{4}-\d{2}-\d{2}$/.test(date))throw Error('неверная дата');o={id:id(),classId:cl.id,subjectId:su.id,date,time,room:field(r,'Кабинет'),teacher:field(r,'Учитель')}}
if(type==='attendance'){let st=getStudent(field(r,'Ученик','ФИО')),date=field(r,'Дата'),status=field(r,'Статус');if(!st||!date||!status)throw Error('нужны ученик, дата и статус');o={id:id(),studentId:st.id,date,status}}
if(type==='tasks'){let su=getSubject(field(r,'Предмет'));let title=field(r,'Название','Задание','title');if(!su||!title)throw Error('нужны предмет и название');o={id:id(),subjectId:su.id,title,body:field(r,'Описание','Текст'),due:field(r,'Срок','Дата сдачи')}}
if(o){db[target].push(o);added++}}catch(e){errors.push('Строка '+(i+2)+': '+e.message)}});save();let msg=`Импортировано: ${added}. Ошибок: ${errors.length}.`;$('#importPreview').innerHTML=`<div class="notice"><b>${esc(msg)}</b>${errors.length?'<br>'+errors.slice(0,12).map(esc).join('<br>'):''}</div><button class="btn" onclick="go('data')">Готово</button>`;toast(msg)}
function downloadTemplate(){let type=$('#importType').value,templates={students:[['ФИО','Класс','Логин'],['Иванов Иван','7А','ivanov_i']],classes:[['Класс','Руководитель'],['7А','Иванова А.А.']],subjects:[['Предмет','Кратко'],['Математика','Мат']],grades:[['Ученик','Предмет','Дата','Оценка','Вид работы','Комментарий'],['Иванов Иван','Математика','2026-09-01','5','Ответ у доски','']],lessons:[['Класс','Предмет','Дата','Время','Кабинет','Учитель'],['7А','Математика','2026-09-01','09:00','12','Иванова А.А.']],attendance:[['Ученик','Дата','Статус'],['Иванов Иван','2026-09-01','Присутствовал']],tasks:[['Предмет','Название','Описание','Срок'],['Математика','Упражнение 5','Решить задачи','2026-09-02']]};if(type==='json')return toast('Для JSON используйте файл резервной копии');csv('shkola-template-'+type+'.csv',templates[type]||[])}
function csv(name,rows){let data=rows.map(r=>r.map(v=>'"'+String(v??'').replace(/"/g,'""')+'"').join(';')).join('\r\n');let a=document.createElement('a'),u=URL.createObjectURL(new Blob(['\ufeff'+data],{type:'text/csv;charset=utf-8'}));a.href=u;a.download=name;a.click();URL.revokeObjectURL(u)}
function exportGrades(){csv('journal.csv',[['Ученик','Класс','Предмет','Дата','Оценка','Вид работы','Комментарий'],...db.grades.map(g=>[byId(g.studentId)?.name,className(byId(g.studentId)?.classId),subjectName(g.subjectId),g.date,g.value,g.kind||'',g.comment])])}
function exportAttendance(){csv('attendance.csv',[['Ученик','Дата','Статус'],...db.attendance.map(a=>[byId(a.studentId)?.name,a.date,a.status])])}
function exportUsers(){csv('users.csv',[['ФИО','Роль','Логин','Класс'],...db.users.map(u=>[u.name,roles[u.role],u.login,className(u.classId)])])}
function backup(){let a=document.createElement('a'),u=URL.createObjectURL(new Blob([JSON.stringify(db,null,2)],{type:'application/json'}));a.href=u;a.download='shkola-online-backup.json';a.click();URL.revokeObjectURL(u)}
$('#loginForm').addEventListener('submit',e=>{e.preventDefault();let login=$('#loginName').value.trim(),pass=$('#loginPass').value;if(!db.users.length){let u={id:id(),name:'Администратор школы',login,pass,role:'admin'};db.users.push(u);save();enter(u);toast('Создан первый администратор')}else{let u=db.users.find(x=>x.login===login&&x.pass===pass);if(!u)return toast('Неверный логин или пароль');enter(u)}});
document.querySelector('.top-right .btn').addEventListener('click',logout);
(async()=>{await load();poll()})();
</script></body></html>"##;

static REV: AtomicU64 = AtomicU64::new(1);

const CORS: &str = "Access-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, PUT, OPTIONS\r\nAccess-Control-Allow-Headers: content-type\r\nAccess-Control-Expose-Headers: X-Rev\r\n";

fn data_dir() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir());
    let dir = base.join("ShkolaOnline");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn db_file() -> PathBuf {
    data_dir().join("db.json")
}

fn find_headers_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n").map(|p| p + 4)
}

fn content_length(head: &str) -> usize {
    head.lines()
        .find_map(|l| {
            l.to_ascii_lowercase()
                .strip_prefix("content-length:")
                .map(|v| v.trim().parse().unwrap_or(0))
        })
        .unwrap_or(0)
}

fn read_request(stream: &mut TcpStream) -> Option<(String, Vec<u8>)> {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        let n = stream.read(&mut chunk).ok()?;
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&chunk[..n]);
        if let Some(pos) = find_headers_end(&buf) {
            let head = String::from_utf8_lossy(&buf[..pos]).to_string();
            let need = content_length(&head);
            let mut body = buf[pos..].to_vec();
            while body.len() < need {
                let n = stream.read(&mut chunk).ok()?;
                if n == 0 {
                    break;
                }
                body.extend_from_slice(&chunk[..n]);
            }
            body.truncate(need);
            return Some((head, body));
        }
        if buf.len() > 8 * 1024 * 1024 {
            return None;
        }
    }
}

fn start_server() -> u16 {
    let mut listener = None;
    for port in PORT..PORT + 12 {
        if let Ok(l) = TcpListener::bind(("127.0.0.1", port)) {
            listener = Some(l);
            break;
        }
    }
    let listener = listener.expect("не удалось занять локальный порт");
    let port = listener.local_addr().expect("local_addr").port();

    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let Some((head, body)) = read_request(&mut stream) else { continue };

            let mut parts = head.lines().next().unwrap_or("").split_whitespace();
            let method = parts.next().unwrap_or("").to_string();
            let path = parts
                .next()
                .unwrap_or("/")
                .split('?')
                .next()
                .unwrap_or("/")
                .to_string();

            let rev = REV.load(Ordering::SeqCst);

            let response = match (method.as_str(), path.as_str()) {
                ("OPTIONS", _) => {
                    format!("HTTP/1.1 204 No Content\r\n{CORS}Connection: close\r\n\r\n")
                }
                ("GET", "/api/rev") => {
                    let b = rev.to_string();
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nX-Rev: {rev}\r\n{CORS}Cache-Control: no-store\r\nConnection: close\r\n\r\n{b}",
                        b.len()
                    )
                }
                ("GET", "/api/db") => {
                    let b = fs::read_to_string(db_file()).unwrap_or_else(|_| "{}".to_string());
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nX-Rev: {rev}\r\n{CORS}Cache-Control: no-store\r\nConnection: close\r\n\r\n{b}",
                        b.len()
                    )
                }
                ("PUT", "/api/db") => {
                    let file = db_file();
                    let tmp = file.with_extension("json.tmp");
                    let ok = fs::write(&tmp, &body).is_ok() && fs::rename(&tmp, &file).is_ok();
                    if ok {
                        let new_rev = REV.fetch_add(1, Ordering::SeqCst) + 1;
                        format!(
                            "HTTP/1.1 204 No Content\r\nX-Rev: {new_rev}\r\n{CORS}Connection: close\r\n\r\n"
                        )
                    } else {
                        format!(
                            "HTTP/1.1 500 Internal Server Error\r\n{CORS}Content-Length: 0\r\nConnection: close\r\n\r\n"
                        )
                    }
                }
                ("GET", "/") | ("GET", "/index.html") => format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\n{CORS}Cache-Control: no-store\r\nConnection: close\r\n\r\n{}",
                    INDEX_HTML.len(),
                    INDEX_HTML
                ),
                _ => format!("HTTP/1.1 204 No Content\r\n{CORS}Connection: close\r\n\r\n"),
            };

            let _ = stream.write_all(response.as_bytes());
            let _ = stream.flush();
        }
    });

    port
}

fn main() {
    std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", data_dir());

    let port = start_server();
    let url = format!("http://127.0.0.1:{port}/");

    let event_loop: EventLoop<()> = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("Школа Онлайн — учебный портал")
        .with_inner_size(LogicalSize::new(1440.0, 900.0))
        .with_min_inner_size(LogicalSize::new(900.0, 600.0))
        .build(&event_loop)
        .expect("не удалось создать окно");

    let _webview: WebView = WebViewBuilder::new()
        .with_url(url)
        .build(&window)
        .expect("не удалось создать WebView (нужен WebView2 Runtime)");

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            *control_flow = ControlFlow::Exit;
        }
    });
}
