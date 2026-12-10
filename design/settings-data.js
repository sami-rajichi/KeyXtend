// Settings mock-up data: theme palettes (crates/kx-theme/tokens/themes/*.toml), the features, their rows and limits.
'use strict';

// Palettes from the theme files; fonts in the files' order, with Noto Sans as Native's web stand-in for Segoe UI.
const T = {
  native:{rKey:4, rWin:8, g:4, fw:400, ar:1.12, latin:'"Segoe UI Variable Text","Segoe UI","Noto Sans",sans-serif', arabic:'"Segoe UI","Noto Sans Arabic",sans-serif',
    light:{plate:'#E9EBEB',key:'#FFFFFF',keyMod:'#EBEBEB',keyAct:'#F7F7F7',enter:'#005FB8',enterInk:'#FFFFFF',danger:'#EBEBEB',dangerInk:'#1B1B1B',legend:'#1B1B1B',legendMod:'#1B1B1B',legend2:'#5F5F5F',legend2p:'#5F5F5F',legendAct:'#1B1B1B',
      on:'#005FB8',onInk:'#FFFFFF',ledOn:'#005FB8',ledOff:'#00000000',ring:'#005FB8',accInk:'#005FB8',badgeBg:'#005FB8',badgeInk:'#FFFFFF',rec:'#C42B1C',recInk:'#FFFFFF',warn:'#FFF4CE',warnInk:'#9D5D00',
      popBg:'#F9F9F9',popInk:'#1B1B1B',popMuted:'#5F5F5F',popLine:'#00000017',popHover:'#0000000B',popSel:'#DCE9F7',chipBg:'#0000000E',
      keyShadow:'inset 0 -1px 0 #00000024, 0 0 0 1px #0000000B',winShadow:'0 12px 32px #00000038, 0 0 0 1px #00000014'},
    dark:{plate:'#2C2F33',key:'#3B3E43',keyMod:'#34373C',keyAct:'#373A3F',enter:'#7CB7F0',enterInk:'#10202E',danger:'#34373C',dangerInk:'#E3E5E8',legend:'#E3E5E8',legendMod:'#E3E5E8',legend2:'#BABEC3',legend2p:'#BABEC3',legendAct:'#E3E5E8',
      on:'#7CB7F0',onInk:'#10202E',ledOn:'#7CB7F0',ledOff:'#00000000',ring:'#7CB7F0',accInk:'#7CB7F0',badgeBg:'#7CB7F0',badgeInk:'#10202E',rec:'#E8848F',recInk:'#2A0E12',warn:'#433519',warnInk:'#FCE100',
      popBg:'#33363B',popInk:'#E3E5E8',popMuted:'#A9AEB5',popLine:'#FFFFFF17',popHover:'#FFFFFF0E',popSel:'#2E4760',chipBg:'#FFFFFF12',
      keyShadow:'inset 0 -1px 0 #00000047, 0 0 0 1px #FFFFFF0A',winShadow:'0 14px 34px #00000066, 0 0 0 1px #FFFFFF0F'}},
  et66:{rKey:9, rWin:14, g:5, fw:500, ar:1.14, latin:'"IBM Plex Sans",sans-serif', arabic:'"IBM Plex Sans Arabic","Noto Sans Arabic",sans-serif',
    light:{plate:'#E4E1DA',key:'#F8F6F1',keyMod:'#CDBBA7',keyAct:'#F8F6F1',enter:'#F2C400',enterInk:'#1D1B18',danger:'#CDBBA7',dangerInk:'#1D1B18',legend:'#1D1B18',legendMod:'#1D1B18',legend2:'#5A554D',legend2p:'#69635B',legendAct:'#1D1B18',
      on:'#FFFFFF',onInk:'#795D00',ledOn:'#2F7A4C',ledOff:'#D3CEC4',ring:'#947700',accInk:'#795D00',badgeBg:'#1D1B18',badgeInk:'#F2C400',rec:'#C42B1C',recInk:'#FFFFFF',warn:'#F7E6C4',warnInk:'#8A5400',
      popBg:'#FBFAF7',popInk:'#1D1B18',popMuted:'#6B655C',popLine:'#00000017',popHover:'#0000000A',popSel:'#F3E7C0',chipBg:'#F8F6F1',
      keyShadow:'0 1px 0 #3C322847, inset 0 1px 0 #FFFFFFBF',winShadow:'0 14px 34px #281E1440, 0 0 0 1px #0000000F'},
    dark:{plate:'#2A2826',key:'#3A3734',keyMod:'#6B5645',keyAct:'#3A3734',enter:'#E6BE3A',enterInk:'#2A2418',danger:'#6B5645',dangerInk:'#F0ECE4',legend:'#EDE8DF',legendMod:'#F3EEE6',legend2:'#CBC5BE',legend2p:'#CBC5BE',legendAct:'#EDE8DF',
      on:'#3F3B37',onInk:'#E6BE3A',ledOn:'#6CC08A',ledOff:'#4A4642',ring:'#E6BE3A',accInk:'#E6BE3A',badgeBg:'#2A2418',badgeInk:'#E6BE3A',rec:'#FF99A4',recInk:'#2A2418',warn:'#4A3C24',warnInk:'#F0BE5A',
      popBg:'#33302D',popInk:'#EDE8DF',popMuted:'#B3ACA2',popLine:'#FFFFFF14',popHover:'#FFFFFF0D',popSel:'#4A4130',chipBg:'#3A3734',
      keyShadow:'0 1px 0 #00000059, inset 0 1px 0 #FFFFFF0F',winShadow:'0 14px 36px #00000066, 0 0 0 1px #FFFFFF0D'}},
  dolch:{rKey:5, rWin:10, g:3, fw:500, ar:1.1, latin:'Rubik,sans-serif', arabic:'Rubik,"Noto Sans Arabic",sans-serif',
    light:{plate:'#B9BBBE',key:'#E6E7E8',keyMod:'#5F6161',keyAct:'#5F6161',enter:'#00797D',enterInk:'#FFFFFF',danger:'#B83262',dangerInk:'#F7F2EA',legend:'#393B3B',legendMod:'#F7F2EA',legend2:'#575759',legend2p:'#4A4B4D',legendAct:'#F7F2EA',
      on:'#00797D',onInk:'#FFFFFF',ledOn:'#7FF4F7',ledOff:'#00000000',ring:'#00696D',accInk:'#00696D',badgeBg:'#393B3B',badgeInk:'#7FE6E9',rec:'#B83262',recInk:'#FFFFFF',warn:'#F1DFB8',warnInk:'#865000',
      popBg:'#E6E7E8',popInk:'#393B3B',popMuted:'#5F6161',popLine:'#0000001F',popHover:'#0000000D',popSel:'#CBEDEE',chipBg:'#D4D6D8',
      keySk:'#C5C7CA',modSk:'#4A4C4C',enterSk:'#006D70',dangerSk:'#952749',onSk:'#006D70',
      keyShadow:'0 1px 1px #00000040',winShadow:'0 14px 34px #00000047, 0 0 0 1px #00000014'},
    dark:{plate:'#2A2C2E',key:'#4A4D4F',keyMod:'#35383B',keyAct:'#35383B',enter:'#137378',enterInk:'#FFFFFF',danger:'#A03D5A',dangerInk:'#F4F1EA',legend:'#EDEAE4',legendMod:'#EDEAE4',legend2:'#E2E4E4',legend2p:'#B0B3B6',legendAct:'#EDEAE4',
      on:'#137378',onInk:'#FFFFFF',ledOn:'#8FF0F2',ledOff:'#00000000',ring:'#3CC0C4',accInk:'#3CC0C4',badgeBg:'#168388',badgeInk:'#FFFFFF',rec:'#A9405F',recInk:'#FFFFFF',warn:'#4B3E26',warnInk:'#EDB956',
      popBg:'#34373A',popInk:'#EDEAE4',popMuted:'#B0B3B6',popLine:'#FFFFFF14',popHover:'#FFFFFF0D',popSel:'#1D4A4C',chipBg:'#3E4144',
      keySk:'#3A3C3E',modSk:'#2B2D30',enterSk:'#106568',dangerSk:'#86314B',onSk:'#106568',
      keyShadow:'0 1px 1px #00000059',winShadow:'0 14px 36px #0000006B, 0 0 0 1px #FFFFFF0D'}}
};

// The desktop behind the window (keyboard-style-lab.html --wall-a/b/c).
const WALL = {light:'linear-gradient(155deg,#66798A,#9CA9AE 62%,#C9CEC7)', dark:'linear-gradient(155deg,#26303A,#34414A 62%,#46524F)'};
// The stage is one window on that desktop, at scale 1; lists page by PER rows (ADR-0008) and tiles by TILES.
const W = 920, H = 600, WIN = {x:20, y:20, w:880, h:560};
const PER = 5, TILES = 12, MAIL_MAX = 20;

// The features in rail order: their icon, main rows and Advanced rows (row ids below).
const FEATS = [
  {id:'look', icon:'palette', main:['lookMode']},
  {id:'sound', icon:'volume-2', main:['volume','keySnd','rcSnd','grabUp','grabDrop','ring'], adv:['badge','tips']},
  {id:'kb', icon:'keyboard', main:['size','repWait','repEvery','bubble','arrange','parts'], adv:['apps','bsGap']},
  {id:'lang', icon:'languages', main:['langKey']},
  {id:'mouse', icon:'mouse-pointer-click', main:['hold']},
  {id:'scroll', icon:'mouse', main:['slow','fast','stopAfter','stopEnd','stopClick']},
  {id:'predict', icon:'text-cursor-input', main:['predOn','learn','chips','emails'], adv:['uses','forget','back','mostMails','mailLetters']},
  {id:'clip', icon:'clipboard-list', main:['keepText','keepMedia','mostItems','sysKey'], adv:['disk','free','largest','follow','breaks','sep','title','preview','thumb']},
  {id:'fill', icon:'key-round', main:['backup','pwLen'], adv:['check','remind','shortest','fieldGap','entries','fields','longest']},
  {id:'sel', icon:'text-select', main:['selOn','selKeys','caretPaste','caretStay','whileMin','trInto','trSite']},
  {id:'voice', icon:'mic', main:['voiceOn','voicePanel'], adv:['helperWait','loadWait','warmWait','cloudWait','cloudTries','piece','padding','joiner']},
  {id:'snip', icon:'scissors', main:['snipPanel'], adv:['snipDays','snipFree','undoSteps','minSide']},
  {id:'sys', icon:'blocks', main:['featOn','folder'], adv:['logLevel','logSize']}
];

// Each row's control: t is step (min, max, step), list (vals), sw, seg (opts), chips, nav (to a view), act, line, val or keys4.
// u is the unit; dep names the switches that must be on; minRef and maxRef tie two steppers.
const ROWS = {
  lookMode:{t:'seg', opts:['light','dark','system'], def:'system'},
  volume:{t:'step', min:0, max:100, step:5, def:15, u:'pct'},
  keySnd:{t:'sw', def:true}, rcSnd:{t:'sw', def:true}, grabUp:{t:'sw', def:true}, grabDrop:{t:'sw', def:true}, ring:{t:'sw', def:true},
  badge:{t:'sw', def:true}, tips:{t:'sw', def:true},
  size:{t:'step', min:80, max:180, step:5, def:100, u:'pct', reset:true},
  repWait:{t:'step', min:0.3, max:3, step:0.1, def:0.8, u:'s', dp:1},
  repEvery:{t:'step', min:0.03, max:1, step:0.01, def:0.1, u:'s', dp:2, every:true},
  bubble:{t:'seg', opts:['left','right'], def:'right'},
  arrange:{t:'nav', to:'arrange', icon:'layout-grid'}, parts:{t:'nav', to:'parts', icon:'panels-top-left'},
  apps:{t:'nav', to:'apps', icon:'app-window'}, bsGap:{t:'step', min:0, max:50, step:5, def:10, u:'ms'},
  langKey:{t:'langkey', opts:['carousel','cycle','list'], def:'carousel'},
  hold:{t:'step', min:0.5, max:3, step:0.1, def:1.5, u:'s', dp:1},
  slow:{t:'step', min:1, max:60, step:1, def:3, maxRef:'fast'}, fast:{t:'step', min:1, max:60, step:1, def:10, minRef:'slow'},
  stopAfter:{t:'list', vals:[0,10,30,60,120,300,600,1800], def:120, u:'dur'}, stopEnd:{t:'sw', def:true}, stopClick:{t:'sw', def:true},
  predOn:{t:'sw', def:true}, learn:{t:'sw', def:true, dep:['predOn']}, chips:{t:'step', min:3, max:7, step:1, def:5, dep:['predOn']},
  emails:{t:'nav', to:'emails', icon:'at-sign', dep:['predOn']},
  uses:{t:'step', min:1, max:9, step:1, def:2}, forget:{t:'list', vals:[30,60,90,180,300,365,730,1825,3650], def:300, u:'d'},
  back:{t:'step', min:1, max:4, step:1, def:2}, mostMails:{t:'list', vals:[5,10,20,50,100,200], def:50}, mailLetters:{t:'step', min:1, max:10, step:1, def:2},
  keepText:{t:'step', min:1, max:7, step:1, def:7, u:'d'}, keepMedia:{t:'step', min:1, max:7, step:1, def:1, u:'d'},
  mostItems:{t:'list', vals:[1,10,50,100,250,500,1000,2000,5000], def:1000}, sysKey:{t:'sw', def:true, keys:[['win-logo','Win'],['','V']]},
  disk:{t:'list', vals:[64,128,256,512,1024,2048,4096,8192,16384], def:1024, u:'mb'},
  free:{t:'list', vals:[256,512,1024,2048,4096,8192,16384,32768,65536], def:2048, u:'mb'},
  largest:{t:'list', vals:[1,2,4,8,16,32,64], def:32, u:'mb'}, follow:{t:'list', vals:[10,30,60,120,300,600], def:120, u:'dur'},
  breaks:{t:'step', min:1, max:3, step:1, def:2}, sep:{t:'line', def:''},
  title:{t:'list', vals:[40,80,150,300,450,600], def:300}, preview:{t:'list', vals:[1000,5000,10000,20000,50000,100000], def:20000},
  thumb:{t:'list', vals:[32,64,128,256,512], def:128, u:'px'},
  backup:{t:'act', icon:'archive'}, pwLen:{t:'step', min:8, max:64, step:1, def:20},
  check:{t:'chips', opts:[1,3,7,14,30], def:7, u:'d'}, remind:{t:'list', vals:[1,2,4,8,12,24,48,72,168], def:24, u:'h'},
  shortest:{t:'step', min:8, max:64, step:1, def:8}, fieldGap:{t:'list', vals:[20,50,100,150,250,500,1000,2000], def:150, u:'ms'},
  entries:{t:'list', vals:[1,10,100,500,1000,2000,5000,10000], def:2000}, fields:{t:'list', vals:[1,5,10,20,30,50,100], def:30},
  longest:{t:'list', vals:[8,64,256,500,1000,2000,4000], def:1000},
  selOn:{t:'sw', def:true}, selKeys:{t:'keys4', def:{copy:true, cut:true, paste:true, translate:true}, dep:['selOn']},
  caretPaste:{t:'sw', def:true, dep:['selOn']}, caretStay:{t:'step', min:2, max:30, step:1, def:5, u:'s', dep:['selOn','caretPaste']},
  whileMin:{t:'sw', def:true, dep:['selOn']}, trInto:{t:'nav', to:'translate', icon:'languages', dep:['selOn']}, trSite:{t:'val', icon:'globe', val:'Google', dep:['selOn']},
  voiceOn:{t:'sw', def:true}, voicePanel:{t:'act', icon:'mic', dep:['voiceOn']},
  helperWait:{t:'list', vals:[0.5,1,2,3,5,10,20,30], def:3, u:'s'}, loadWait:{t:'list', vals:[5,10,30,60,120,300,600], def:60, u:'s'},
  warmWait:{t:'list', vals:[30,60,120,180,300,600,1200,1800], def:180, u:'s'}, cloudWait:{t:'list', vals:[5,10,20,30,60,120,180,300], def:60, u:'s'},
  cloudTries:{t:'step', min:1, max:5, step:1, def:2}, piece:{t:'list', vals:[10,15,20,30,45,60,90,120], def:30, u:'s'},
  padding:{t:'step', min:0, max:2, step:0.1, def:0.3, u:'s', dp:1}, joiner:{t:'line', def:' '},
  snipPanel:{t:'act', icon:'scissors-line-dashed'}, snipDays:{t:'step', min:1, max:7, step:1, def:1, u:'d'},
  snipFree:{t:'list', vals:[0.5,1,2,5,10,20], def:2, u:'gb'}, undoSteps:{t:'step', min:10, max:200, step:10, def:50},
  minSide:{t:'list', vals:[1,2,4,8,16,32,64], def:8, u:'px'},
  featOn:{t:'nav', to:'features', icon:'toggle-right'}, folder:{t:'act', icon:'folder-open'},
  logLevel:{t:'seg', opts:['error','warn','info','debug','trace'], def:'info'}, logSize:{t:'list', vals:[1,2,5,10,20,50,100], def:10, u:'mb'}
};

// Sub-pages: the view each one returns to, and the feature it belongs to.
const VIEWS = {adv:'main', arrange:'main', parts:'main', apps:'adv', appsAdd:'apps', emails:'main', emailAdd:'emails', translate:'main', features:'main', line:'adv'};
// Keyboard parts (switch ids) and the features the system page turns on or off; voice waits for its helper.
const PARTS = ['sizeBtns','modeBtn','wordBtn','side'];
const FEATURE_SW = [['fMouse','mouse-pointer-click'],['fScroll','mouse'],['fPredict','text-cursor-input'],['fClip','clipboard-list'],['fFill','key-round'],['fSel','text-select'],['fVoice','mic'],['fSnip','scissors'],['fPower','power']];
const SEL_KEYS = [['copy','copy'],['cut','scissors'],['paste','clipboard-paste'],['translate','languages']];

// Every shortcut the platform table knows, in its first order: id and Lucide icon.
const SHORTS = [['copy','copy'],['cut','scissors'],['paste','clipboard-paste'],['undo','undo-2'],['redo','redo-2'],['selAll','text-select'],['copyAll','clipboard-copy'],
  ['save','save'],['saveAs','save-all'],['print','printer'],['find','search'],['findNext','search-check'],['replace','replace'],['newTab','plus'],['closeTab','x'],
  ['reopenTab','history'],['nextTab','arrow-right-to-line'],['prevTab','arrow-left-to-line'],['newWin','app-window'],['closeWin','square-x'],['switchApp','arrow-left-right'],
  ['desktop','monitor-down'],['min','minimize-2'],['max','maximize-2'],['snapL','panel-left'],['snapR','panel-right'],['zoomIn','a-arrow-up'],['zoomOut','a-arrow-down'],
  ['refresh','refresh-cw'],['back','arrow-left'],['fwd','arrow-right'],['addr','link'],['rename','pencil-line'],['del','trash-2'],['props','info'],['taskMgr','activity'],
  ['emoji','smile'],['fkeys','keyboard']];

// Translate targets: code, own name; the user's own keyboard languages first.
const OWN = ['en','fr','ar'];
const TLANGS = [['en','English'],['fr','Français'],['ar','العربية'],['de','Deutsch'],['es','Español'],['it','Italiano'],['pt','Português'],['nl','Nederlands'],
  ['tr','Türkçe'],['pl','Polski'],['ru','Русский'],['uk','Українська'],['el','Ελληνικά'],['fa','فارسی'],['ur','اردو'],['hi','हिन्दी'],
  ['zh','中文'],['ja','日本語'],['ko','한국어'],['id','Bahasa Indonesia'],['sv','Svenska']];
const RTL = ['ar','fa','ur'];

// Apps open now, with icons; scrcpy is already in the list.
const RUNNING = [['notepad','notebook-pen'],['browser','globe'],['files','folder'],['terminal','square-terminal'],['scrcpy','smartphone'],
  ['calc','calculator'],['mail','mail'],['music','music'],['photos','image'],['paint','brush']];
const MAILS = ['gmail.com','outlook.com','yahoo.com','hotmail.com','icloud.com','live.com','aol.com','gmx.com'];
const MAIL_RE = /^[a-z0-9-]+(\.[a-z0-9-]+)+$/i;
// The language key as each design draws it: the layouts' short names, the current one in the middle.
const LK_NAMES = ['ع', 'EN', 'FR'];
// What the typed line shows in turn, each click on it standing in for typing on the keyboard.
const TYPED = {emailAdd:['proton','proton.me','mail.example.org','example'], sep:['',' | ',' — ','; '], joiner:[' ','\n',' · ']};

// A Lucide icon by its kebab-case name, drawn from the UMD build; win-logo is our own drawing.
function ic(name, px) {
  const size = px ? ' width="' + px + '" height="' + px + '"' : '';
  if (name === 'win-logo') return '<svg class="i"' + size + ' viewBox="0 0 24 24" aria-hidden="true"><path fill="currentColor" d="M3.5 3.5h8v8h-8zM12.5 3.5h8v8h-8zM3.5 12.5h8v8h-8zM12.5 12.5h8v8h-8z"/></svg>';
  const pascal = name.split('-').map(p => p.charAt(0).toUpperCase() + p.slice(1)).join('');
  const LU = window.lucide || {};
  const node = LU[pascal] || (LU.icons && LU.icons[pascal]);
  if (!node) return '<span class="i i-fb">' + name.charAt(0) + '</span>';
  const draw = n => n.map(([t, a, c]) => '<' + t + ' ' + Object.entries(a).map(([k, v]) => k + '="' + v + '"').join(' ') + '>' + (c ? draw(c) : '') + '</' + t + '>').join('');
  return '<svg class="i"' + size + ' viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">' + draw(node) + '</svg>';
}
