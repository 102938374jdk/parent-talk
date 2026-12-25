// 插圖：全部手寫 SVG。主題是「夜裡亮著的窗」。
// defs()＝每頁放一次的共用定義；window(分類)＝一扇亮著的窗，裡面是那個分類的房間；skyline()＝首頁的夜晚公寓。

pub fn defs() -> &'static str {
    r#"<svg width='0' height='0' style='position:absolute' aria-hidden='true' focusable='false'><defs>
<filter id='gr' x='0' y='0' width='100%' height='100%'><feTurbulence type='fractalNoise' baseFrequency='.9' numOctaves='2' seed='3'/><feColorMatrix values='0 0 0 0 .3 0 0 0 0 .16 0 0 0 0 .16 0 0 0 .5 -.12'/></filter>
<filter id='sh' x='-20%' y='-20%' width='140%' height='150%'><feDropShadow dx='0' dy='2' stdDeviation='2' flood-color='#3a1c14' flood-opacity='.35'/></filter>
<radialGradient id='halo'><stop stop-color='#ffd98a' stop-opacity='.6'/><stop offset='.6' stop-color='#ffb96a' stop-opacity='.26'/><stop offset='1' stop-color='#ffb96a' stop-opacity='0'/></radialGradient>
<radialGradient id='vig' cx='.5' cy='.45' r='.75'><stop offset='.55' stop-color='#3a1c30' stop-opacity='0'/><stop offset='1' stop-color='#2a1430' stop-opacity='.5'/></radialGradient>
<radialGradient id='lg'><stop stop-color='#fff6c8' stop-opacity='.95'/><stop offset='.35' stop-color='#ffe9a0' stop-opacity='.45'/><stop offset='1' stop-color='#ffe9a0' stop-opacity='0'/></radialGradient>
<linearGradient id='cone' x2='0' y2='1'><stop stop-color='#fff8d0' stop-opacity='.8'/><stop offset='1' stop-color='#fff8d0' stop-opacity='.06'/></linearGradient>
<linearGradient id='fr' x2='0' y2='1'><stop stop-color='#fbf1dc'/><stop offset='1' stop-color='#e3cfa9'/></linearGradient>
<linearGradient id='cur' x2='1' y2='0'><stop stop-color='#fff8e8' stop-opacity='.92'/><stop offset='.5' stop-color='#f6e3c0' stop-opacity='.8'/><stop offset='1' stop-color='#fff8e8' stop-opacity='.6'/></linearGradient>
<clipPath id='open'><rect width='320' height='180' rx='3'/></clipPath>
<radialGradient id='moonh'><stop stop-color='#fff1c4' stop-opacity='.5'/><stop offset='.3' stop-color='#f3d8b8' stop-opacity='.2'/><stop offset='1' stop-color='#f3d8b8' stop-opacity='0'/></radialGradient>
</defs></svg>"#
}

const STEAM: &str = "<g fill='none' stroke='#fffaf0' stroke-width='1.6' stroke-linecap='round'><path class='st' d='M0 0q-4-5 0-10t0-10'/><path class='st s2' d='M7 2q-4-5 0-10t0-9'/></g>";

fn scene(group: &str) -> (String, &'static str) {
    let steam = |x: i32, y: i32| format!("<g transform='translate({x} {y})' opacity='.75'>{STEAM}</g>");
    match group {
        "上學" => (format!(r#"<defs><radialGradient id='ws' cx='.3' cy='.4' r='.95'><stop stop-color='#ffe9b0'/><stop offset='.5' stop-color='#efb574'/><stop offset='1' stop-color='#bf6f4a'/></radialGradient></defs>
<rect width='320' height='180' fill='url(#ws)'/>
<g transform='rotate(-3 214 40)'><rect x='188' y='21' width='56' height='42' fill='#7a3a2a' opacity='.28'/><rect x='185' y='18' width='56' height='42' rx='1.5' fill='#fff6e0'/><rect x='185' y='18' width='56' height='9' fill='#e07a52'/><path d='M185 38h56M185 49h56M199 27v33M213 27v33M227 27v33' stroke='#d8b48c' stroke-width='.8'/><rect x='200' y='39' width='12' height='9' fill='#f4c95d'/><rect x='228' y='28' width='12' height='9' fill='#9ccfc4'/><rect x='214' y='50' width='12' height='9' fill='#f1a48a'/><rect x='186' y='39' width='12' height='9' fill='#9ccfc4'/><circle cx='213' cy='18' r='2.6' fill='#c9503a'/></g>
<circle cx='152' cy='39' r='15' fill='#7a3a2a' opacity='.28'/><circle cx='150' cy='36' r='15' fill='#2f6b66'/><circle cx='150' cy='36' r='11.5' fill='#fff6e0'/><path d='M150 27v2M150 43v2M141 36h2M157 36h2' stroke='#b99a78' stroke-width='1.2'/><path d='M150 36v-7M150 36l5.500 3' stroke='#3a2a3a' stroke-width='1.8' stroke-linecap='round'/><circle cx='150' cy='36' r='1.5' fill='#c9503a'/>
<path d='M84 64L40 125H212L110 60z' fill='url(#cone)'/>
<rect y='124' width='320' height='56' fill='#7a4128'/><rect y='124' width='320' height='8' fill='#b46d3d'/><rect y='124' width='320' height='1.8' fill='#e6aa68'/><ellipse cx='126' cy='127' rx='84' ry='3.4' fill='#ffe2a0' opacity='.6'/><rect y='132' width='320' height='3.500' fill='#4f2618' opacity='.5'/>
<rect x='34' y='143' width='110' height='30' rx='2' fill='#8a4c2e'/><rect x='34' y='143' width='110' height='2' fill='#a8623c'/><rect x='79' y='155' width='20' height='4' rx='2' fill='#e9b440'/><rect x='176' y='143' width='110' height='30' rx='2' fill='#8a4c2e'/><rect x='176' y='143' width='110' height='2' fill='#a8623c'/><rect x='221' y='155' width='20' height='4' rx='2' fill='#e9b440'/>
<ellipse cx='50' cy='123.500' rx='17' ry='3.600' fill='#234f55'/><path d='M50 122L62 80L92 60' stroke='#2c5f66' stroke-width='3.600' fill='none' stroke-linecap='round' stroke-linejoin='round'/><circle cx='62' cy='80' r='3.400' fill='#e9b440'/><path d='M80 50l32 7-9 15q-17 3-29-7z' fill='#3f8a86'/><path d='M80 50l32 7-3 5-31-8z' fill='#64b0a6'/><ellipse cx='91' cy='68' rx='10' ry='4' transform='rotate(12 91 68)' fill='#fffbe0'/><circle cx='91' cy='70' r='22' fill='url(#lg)' opacity='.7'/>
<ellipse cx='150' cy='128' rx='48' ry='2.500' fill='#3a1c14' opacity='.3'/><path d='M106 127l44-2 44 2v-4l-44-3-44 3z' fill='#c9503a'/><path d='M108 123q22-12 42-5v8q-20-6-42 1z' fill='#fffaea'/><path d='M150 118q20-7 42 5v4q-22-7-42-1z' fill='#f1dfbb'/><path d='M116 120q14-6 28-3M116 123q14-5 28-2M156 117q14-3 28 3M156 120.500q14-3 28 3' stroke='#b99a78' stroke-width='.8' fill='none'/>
<path d='M199 128l24-4' stroke='#e9b440' stroke-width='2.400' stroke-linecap='round'/><path d='M223 124l4-.7' stroke='#3a2a3a' stroke-width='2.400' stroke-linecap='round'/>
<ellipse cx='272' cy='125.500' rx='36' ry='3.500' fill='#3a1c14' opacity='.42'/><path d='M258 66q0-13 13-13t13 13' fill='none' stroke='#234f55' stroke-width='4' stroke-linecap='round'/>
<path d='M242 125V88q0-24 29-24t29 24v37z' fill='#2f6f7a'/><path d='M242 125V88q0-22 23-24-11 8-11 26v35z' fill='#55a3aa'/><path d='M285 66q15 5 15 22v37h-9V90q0-14-6-24z' fill='#1f4d57'/>
<rect x='251' y='97' width='40' height='26' rx='6' fill='#3f8a86'/><path d='M251 105h40' stroke='#1f4d57' stroke-width='1.600'/><rect x='268' y='102' width='7' height='6' rx='1.500' fill='#e9b440'/><path d='M252 80h38' stroke='#1f4d57' stroke-width='1.600' stroke-dasharray='3 2'/>
<path d='M246 97v9' stroke='#fff6e0' stroke-width='1'/><path d='M246 105l1.500 3.200 3.500.4-2.600 2.400.7 3.500-3.100-1.800-3.100 1.800.7-3.500-2.600-2.400 3.500-.4z' fill='#f4c95d'/>"#), "書桌上亮著檯燈，課本攤開，書包靠在旁邊"),

        "手機" => (r#"<defs><linearGradient id='wp' x2='0' y2='1'><stop stop-color='#232f58'/><stop offset='1' stop-color='#3a5684'/></linearGradient><radialGradient id='gp'><stop stop-color='#d4fbff' stop-opacity='.95'/><stop offset='.4' stop-color='#7fd6e6' stop-opacity='.5'/><stop offset='1' stop-color='#7fd6e6' stop-opacity='0'/></radialGradient></defs>
<rect width='320' height='180' fill='url(#wp)'/>
<path d='M36 20q62 30 124 8t150 14' fill='none' stroke='#6076a6' stroke-width='1'/>
<g fill='#ffe29a'><circle class='tw' cx='62' cy='32' r='2.600'/><circle class='tw t2' cx='96' cy='39' r='2.600'/><circle class='tw' cx='130' cy='37' r='2.600'/><circle class='tw t2' cx='164' cy='28' r='2.600'/><circle class='tw' cx='200' cy='26' r='2.600'/><circle class='tw t2' cx='238' cy='31' r='2.600'/><circle class='tw' cx='276' cy='38' r='2.600'/></g>
<g transform='rotate(2 190 74)'><rect x='170' y='50' width='40' height='52' rx='1.500' fill='#16203f' opacity='.5' transform='translate(2 3)'/><rect x='170' y='50' width='40' height='52' rx='1.500' fill='#44609a'/><circle cx='190' cy='70' r='10' fill='#f6e3a4'/><circle cx='194' cy='67' r='9' fill='#44609a'/><path d='M176 94l8-9 6 6 5-4 9 7z' fill='#2c416f'/></g>
<rect y='150' width='320' height='30' fill='#1a2444'/><rect y='150' width='320' height='2' fill='#4a6699'/>
<rect x='30' y='70' width='13' height='84' rx='5' fill='#6d4630'/><rect x='30' y='70' width='5' height='84' rx='2.500' fill='#8a5f44'/>
<rect x='38' y='131' width='196' height='21' rx='4' fill='#4a342c'/><rect x='38' y='121' width='196' height='15' rx='6' fill='#cfd3ea'/>
<path d='M46 123q-5-20 14-20h24q14 0 12 20z' fill='#eef0fa'/><path d='M84 103q14 0 12 20H82q8-8 2-20z' fill='#b9c0de'/>
<ellipse cx='128' cy='110' rx='86' ry='46' fill='url(#gp)'/>
<path d='M74 136q3-36 40-43 27-5 50 6 28 13 70 26v11H74z' fill='#4a6cb0'/><path d='M164 99q28 13 70 26v11h-52q4-22-18-37z' fill='#39568f'/>
<g fill='#8fa9dc' opacity='.8'><circle cx='112' cy='108' r='2.500'/><circle cx='138' cy='116' r='2.500'/><circle cx='98' cy='124' r='2.500'/><circle cx='162' cy='124' r='2.500'/><circle cx='190' cy='118' r='2.500'/><circle cx='126' cy='128' r='2.500'/><circle cx='210' cy='130' r='2.500'/></g>
<path d='M74 136q3-36 40-43 27-5 50 6' fill='none' stroke='#c2f5fa' stroke-width='2.200' stroke-linecap='round'/>
<path d='M76 136q5-13 20-15l-3 15z' fill='#e6fdff'/><ellipse cx='84' cy='134' rx='22' ry='5' fill='#bff3f8' opacity='.55'/>
<rect x='262' y='84' width='12' height='14' rx='2' fill='#e8e4f0'/><path d='M266 89v3M270 89v3' stroke='#3a4a78' stroke-width='1.200'/>
<path d='M268 98q0 30-16 36t-22 0' fill='none' stroke='#e8e4f0' stroke-width='1.300'/>
<circle cx='280' cy='100' r='34' fill='url(#lg)' opacity='.75'/>
<rect x='250' y='118' width='56' height='36' rx='3' fill='#6d4630'/><rect x='246' y='113' width='64' height='7' rx='2' fill='#94684a'/><rect x='256' y='127' width='44' height='16' rx='2' fill='#573624'/><circle cx='278' cy='135' r='2.200' fill='#e9b440'/>
<path d='M270 106a11 11 0 0 1 22 0z' fill='#ffe29a'/><rect x='277' y='106' width='8' height='7' fill='#c98a4a'/>
<ellipse cx='150' cy='166' rx='26' ry='3' fill='#0f1730' opacity='.5'/><path d='M130 165q0-7 9-7t9 7z' fill='#e58a6a'/><path d='M154 167q0-7 9-7t9 7z' fill='#e58a6a'/><path d='M130 165h18M154 167h18' stroke='#b85f44' stroke-width='2'/>"#.to_string(), "夜裡的房間，棉被底下透出手機的光"),

        "心情" => (format!(r#"<defs><radialGradient id='wm' cx='.8' cy='.3' r='.95'><stop stop-color='#ffe6bc'/><stop offset='.5' stop-color='#eeb08a'/><stop offset='1' stop-color='#b3645a'/></radialGradient><linearGradient id='sm' x2='0' y2='1'><stop stop-color='#fff2b0' stop-opacity='.9'/><stop offset='1' stop-color='#fff2b0' stop-opacity='0'/></linearGradient></defs>
<rect width='320' height='180' fill='url(#wm)'/>
<rect y='146' width='320' height='34' fill='#8a4c34'/><rect y='141' width='320' height='6' fill='#f6dcc0' opacity='.75'/><path d='M0 158h320M0 170h320M60 147v11M150 158v12M240 147v11M100 170v10M210 170v10' stroke='#6d3826' stroke-width='.8' opacity='.6'/>
<rect x='42' y='43' width='42' height='34' fill='#7a3a2a' opacity='.25'/><rect x='40' y='40' width='42' height='34' fill='#fff6e0' stroke='#8a5a3c' stroke-width='3'/><circle cx='70' cy='50' r='4' fill='#f4c95d'/><path d='M45 69l10-12 8 8 6-5 9 9z' fill='#7fb79c'/>
<rect x='96' y='17' width='100' height='130' fill='#f8ead0'/><rect x='96' y='17' width='4' height='130' fill='#d9c4a0'/>
<rect x='104' y='25' width='84' height='122' fill='#2f6b66'/><rect x='104' y='25' width='84' height='122' fill='#1c3f48' opacity='.25'/><rect x='181' y='25' width='7' height='122' fill='#4f9a90'/>
<rect x='113' y='34' width='60' height='42' rx='2' fill='#27595a'/><rect x='113' y='86' width='60' height='50' rx='2' fill='#27595a'/><path d='M113 76h60M113 136h60' stroke='#3f857e' stroke-width='1.500'/>
<circle cx='177' cy='82' r='4.600' fill='#e9b440'/><circle cx='178.300' cy='80.600' r='1.600' fill='#fff3c0'/>
<g transform='rotate(5 177 86)'><path d='M170 84h14v24h-14z' fill='#fff6e0'/><circle cx='177' cy='86' r='3' fill='#27595a'/><path d='M173 96h8M173 100h8M173 104h5' stroke='#c9503a' stroke-width='1.300'/></g>
<rect x='104' y='143.500' width='84' height='3.500' fill='#fff6c0'/><path d='M104 147h84l26 33H78z' fill='url(#sm)'/>
<circle cx='256' cy='56' r='46' fill='url(#lg)'/><path d='M243 44h26l-5 19h-16z' fill='#fff8d8'/><rect x='253' y='63' width='6' height='8' fill='#8a5a3c'/><rect x='247' y='71' width='18' height='3.500' rx='1.700' fill='#8a5a3c'/>
<ellipse cx='254' cy='156' rx='38' ry='3.500' fill='#3a1c14' opacity='.4'/>
<path d='M230 128l-5 27M278 128l5 27' stroke='#8a4c2e' stroke-width='4.500' stroke-linecap='round'/><path d='M228 143h52' stroke='#8a4c2e' stroke-width='2.500'/><rect x='222' y='122' width='64' height='7' rx='2.500' fill='#b46d3d'/><rect x='222' y='122' width='64' height='1.800' rx='.9' fill='#e6aa68'/>
<rect x='227' y='118' width='54' height='4.500' rx='2.200' fill='#5e3a3a'/>
<path d='M231 104h28q-1 14-14 14t-14-14z' fill='#fffaea'/><path d='M251 104h8q-1 12-10 14 4-6 2-14z' fill='#e0cfb4'/><path d='M233 104q3-10 10-6l-2 6zM244 104q2-11 11-7l1 7z' fill='#fbeab0'/><path d='M233 104q3-10 10-6M244 104q2-11 11-7' stroke='#d2553f' stroke-width='2' fill='none' stroke-linecap='round'/>
<path d='M264 104h13v14h-13z' fill='#e07a52'/><path d='M273 104h4v14h-4z' fill='#b85a3a'/><path d='M277 107q6 0 6 4t-6 4' fill='none' stroke='#e07a52' stroke-width='2'/>{}
<ellipse cx='66' cy='151' rx='22' ry='3' fill='#3a1c14' opacity='.4'/><path d='M84 148q17 1 14-13' fill='none' stroke='#c9793f' stroke-width='5.500' stroke-linecap='round'/>
<path d='M48 151q-4-24 9-32-3-4-3-9l-1-10 8 5q5-2 10 0l8-5-1 10q0 5-3 9 13 8 9 32z' fill='#e09a52'/><path d='M75 119q13 8 9 32H72q6-16 3-32z' fill='#c9793f'/><path d='M58 126h16M56 134h20M56 142h20' stroke='#b9642f' stroke-width='2.200' stroke-linecap='round' opacity='.7'/><path d='M53 100l8 5-6 3zM79 100l-8 5 6 3z' fill='#b9642f'/>"#, steam(268, 99)), "關著的房門底下透出燈光，門外放著切好的水果和熱茶，貓坐在門口等"),

        "朋友" => (r#"<defs><radialGradient id='wf' cx='.5' cy='.12' r='1'><stop stop-color='#fff2c6'/><stop offset='.5' stop-color='#ecc888'/><stop offset='1' stop-color='#b58252'/></radialGradient></defs>
<rect width='320' height='180' fill='url(#wf)'/>
<rect y='98' width='320' height='52' fill='#3f8a86' opacity='.5'/><rect y='95' width='320' height='4' fill='#2f6b66' opacity='.65'/>
<rect y='150' width='320' height='30' fill='#b88a5c'/><rect y='150' width='320' height='2' fill='#8a5f3c'/><path d='M0 164h320M40 152l-14 28M120 152l-6 28M200 152l6 28M280 152l14 28' stroke='#9a6f48' stroke-width='.9'/>
<path d='M160 0v15' stroke='#3a2a3a' stroke-width='1.500'/><circle cx='160' cy='32' r='44' fill='url(#lg)'/><path d='M143 31q0-16 17-16t17 16z' fill='#e07a52'/><path d='M160 15q17 0 17 16h-8q0-10-9-16z' fill='#b85a3a'/><ellipse cx='160' cy='31' rx='17' ry='3' fill='#fff8d8'/>
<rect x='62' y='45' width='196' height='6' rx='3' fill='#7a3a2a' opacity='.3' transform='translate(0 3)'/><rect x='62' y='45' width='196' height='6' rx='3' fill='#94603e'/>
<g stroke-linecap='round' fill='none'><path d='M148 51v6M172 51v6' stroke='#5e3a2a' stroke-width='2'/><ellipse cx='141' cy='70' rx='10' ry='13.500' stroke='#fffaea' stroke-width='2.600' transform='rotate(-16 141 70)'/><path d='M145 83l8 26' stroke='#d2553f' stroke-width='3.400'/><ellipse cx='179' cy='70' rx='10' ry='13.500' stroke='#fffaea' stroke-width='2.600' transform='rotate(16 179 70)'/><path d='M175 83l-8 26' stroke='#2f6f7a' stroke-width='3.400'/><path d='M133 66l16 6M135 74l12-9M171 72l16-6M173 65l12 9' stroke='#fffaea' stroke-width='.7' opacity='.8'/></g>
<path d='M88 51q9-9 18 0' fill='none' stroke='#8a2f22' stroke-width='3'/><rect x='78' y='58' width='40' height='48' rx='13' fill='#7a3a2a' opacity='.3'/><rect x='76' y='54' width='40' height='48' rx='13' fill='#d2553f'/><path d='M103 54q13 0 13 13v22q0 13-13 13 6-8 6-24t-6-24z' fill='#a83c2c'/><rect x='83' y='76' width='26' height='20' rx='5' fill='#e87a60'/><path d='M83 83h26' stroke='#a83c2c' stroke-width='1.400'/>
<path d='M214 51q9-9 18 0' fill='none' stroke='#9a6a14' stroke-width='3'/><rect x='206' y='58' width='40' height='48' rx='13' fill='#7a3a2a' opacity='.3'/><rect x='204' y='54' width='40' height='48' rx='13' fill='#e9b440'/><path d='M204 67q0-13 13-13-6 8-6 24t6 24q-13 0-13-13z' fill='#f9d778'/><rect x='211' y='76' width='26' height='20' rx='5' fill='#cf9828'/><path d='M211 83h26' stroke='#9a6a14' stroke-width='1.400'/>
<ellipse cx='160' cy='153' rx='100' ry='4' fill='#3a1c14' opacity='.35'/><rect x='80' y='129' width='7' height='23' fill='#7a4128'/><rect x='233' y='129' width='7' height='23' fill='#7a4128'/><rect x='68' y='121' width='184' height='9' rx='2.500' fill='#b46d3d'/><rect x='68' y='121' width='184' height='2' rx='1' fill='#eab878'/>
<path d='M150 99l5-17' stroke='#d2553f' stroke-width='2.600' stroke-linecap='round'/><path d='M137 100h20l-2.800 21h-14.400z' fill='#fffaea' opacity='.92'/><path d='M138.200 109h17.600l-1.600 12h-14.400z' fill='#b9713f'/><g fill='#3a2a3a'><circle cx='143' cy='118' r='1.700'/><circle cx='147.500' cy='118.500' r='1.700'/><circle cx='152' cy='118' r='1.700'/><circle cx='145.500' cy='114.500' r='1.700'/></g><rect x='135.500' y='98' width='23' height='3.200' rx='1.600' fill='#fff'/>
<path d='M173 99l-4-17' stroke='#2f6f7a' stroke-width='2.600' stroke-linecap='round'/><path d='M163 100h20l-2.800 21h-14.400z' fill='#fffaea' opacity='.92'/><path d='M164.200 109h17.600l-1.600 12h-14.400z' fill='#a9c46a'/><g fill='#3a2a3a'><circle cx='169' cy='118' r='1.700'/><circle cx='173.500' cy='118.500' r='1.700'/><circle cx='178' cy='118' r='1.700'/></g><rect x='161.500' y='98' width='23' height='3.200' rx='1.600' fill='#fff'/>
<g id='sn1'><path d='M96 151v-8q0-3 4-3h5l8 5q7 1 7 6z' fill='#fffaea'/><path d='M96 149h24v2.500H96z' fill='#d2553f'/><path d='M104 142l3 3M107 141l3 3' stroke='#d2553f' stroke-width='1'/></g><use href='#sn1' x='20' y='1'/>
<g id='sn2'><path d='M182 151v-9q0-3 4-3h6l9 6q8 1 8 6z' fill='#2f6f7a'/><path d='M182 149h27v2.500h-27z' fill='#fffaea'/><path d='M191 141l3 3M194 140l3 3' stroke='#fffaea' stroke-width='1'/></g><use href='#sn2' x='-24' y='1'/>
<ellipse cx='268' cy='153' rx='16' ry='3' fill='#3a1c14' opacity='.4'/><circle cx='268' cy='138' r='14.500' fill='#d9682f'/><path d='M274 125a14.500 14.500 0 0 1-12 26 14.500 14.500 0 0 0 12-26' fill='#b64f1d'/><path d='M253.500 138h29M268 123.500v29M258 128q9 10 0 20M278 128q-9 10 0 20' fill='none' stroke='#3a1d0e' stroke-width='1.200'/>
<rect x='36' y='116' width='22' height='36' rx='3' fill='#3f8a86'/><rect x='50' y='116' width='8' height='36' rx='3' fill='#2c5f66'/><rect x='34' y='113' width='26' height='5' rx='2.500' fill='#64b0a6'/><path d='M43 114V84q0-6 5.500-6' fill='none' stroke='#3a2a3a' stroke-width='2.600' stroke-linecap='round'/><path d='M52 114V90q0-6-5.500-6' fill='none' stroke='#c9503a' stroke-width='2.600' stroke-linecap='round'/>"#.to_string(), "玄關的長椅上放著兩杯飲料，牆上掛著兩個書包和一對球拍"),

        _ => (format!(r#"<defs><radialGradient id='wh' cx='.47' cy='.3' r='.95'><stop stop-color='#fff2c6'/><stop offset='.5' stop-color='#f0b878'/><stop offset='1' stop-color='#b3623c'/></radialGradient></defs>
<rect width='320' height='180' fill='url(#wh)'/>
<rect y='150' width='320' height='30' fill='#7a4128'/><rect y='146' width='320' height='5' fill='#f6dcc0' opacity='.7'/><path d='M0 164h320' stroke='#5e2f1c' stroke-width='.8'/>
<g transform='rotate(-2 61 50)'><rect x='48' y='33' width='30' height='42' fill='#7a3a2a' opacity='.28'/><rect x='46' y='30' width='30' height='42' rx='1' fill='#fffaea'/><rect x='46' y='30' width='30' height='10' fill='#c9503a'/><path d='M55 47h8q4 0 4 4t-4 4h-6v6h11' fill='none' stroke='#c9503a' stroke-width='3'/><circle cx='54' cy='30' r='1.500' fill='#3a2a3a'/><circle cx='68' cy='30' r='1.500' fill='#3a2a3a'/></g>
<rect x='244' y='106' width='76' height='46' fill='#8a4c2e'/><rect x='240' y='101' width='80' height='7' rx='2' fill='#b46d3d'/><rect x='240' y='101' width='80' height='1.800' fill='#e6aa68'/><path d='M282 112v36' stroke='#6d3826' stroke-width='1.500'/><circle cx='276' cy='130' r='2' fill='#e9b440'/><circle cx='288' cy='130' r='2' fill='#e9b440'/>
<ellipse cx='278' cy='101' rx='24' ry='2.500' fill='#3a1c14' opacity='.4'/><rect x='258' y='77' width='40' height='24' rx='5' fill='#5d9c6b'/><path d='M286 77h7q5 0 5 5v14q0 5-5 5h-7z' fill='#437a52'/><path d='M256 78q22-13 44 0z' fill='#e4e7ea'/><path d='M278 71.500q13 1 22 6.500h-12q-4-4-10-6.500z' fill='#b4bcc4'/><circle cx='278' cy='69.500' r='2.800' fill='#3a2a3a'/><rect x='253' y='82' width='5' height='6' rx='1.500' fill='#3a2a3a'/><rect x='298' y='82' width='5' height='6' rx='1.500' fill='#3a2a3a'/><rect x='272' y='87' width='10' height='9' rx='1.500' fill='#fffaea'/><circle cx='277' cy='91.500' r='1.800' fill='#e0503a'/>
<path d='M150 0v26' stroke='#3a2a3a' stroke-width='1.500'/><path d='M128 50L62 116h176L172 50z' fill='url(#cone)'/><circle cx='150' cy='52' r='40' fill='url(#lg)' opacity='.8'/><path d='M125 49q2-24 25-24t25 24z' fill='#2f6b66'/><path d='M150 25q23 0 25 24h-10q-2-16-15-24z' fill='#234f55'/><ellipse cx='150' cy='49' rx='25' ry='4' fill='#fff8d8'/>
<rect x='68' y='76' width='36' height='42' rx='6' fill='#a8623c'/><path d='M76 84v28M86 84v28M96 84v28' stroke='#7a4128' stroke-width='3' stroke-linecap='round'/><rect x='196' y='76' width='36' height='42' rx='6' fill='#a8623c'/><path d='M204 84v28M214 84v28M224 84v28' stroke='#7a4128' stroke-width='3' stroke-linecap='round'/>
<ellipse cx='150' cy='156' rx='104' ry='4.500' fill='#3a1c14' opacity='.4'/><rect x='58' y='124' width='8' height='31' fill='#7a4128'/><rect x='234' y='124' width='8' height='31' fill='#7a4128'/><rect x='52' y='122' width='196' height='8' fill='#8a4c2e'/><rect x='44' y='114' width='212' height='9' rx='3' fill='#c98550'/><rect x='44' y='114' width='212' height='2.200' rx='1.100' fill='#f4c88e'/>
<ellipse cx='150' cy='115' rx='26' ry='2.500' fill='#3a1c14' opacity='.3'/><rect x='125' y='99' width='7' height='4.500' rx='2' fill='#8a2f22'/><rect x='168' y='99' width='7' height='4.500' rx='2' fill='#8a2f22'/><path d='M131 96h38v14q0 5-5 5h-28q-5 0-5-5z' fill='#d2553f'/><path d='M160 96h9v14q0 5-5 5h-6q3-8 2-19z' fill='#a83c2c'/><ellipse cx='150' cy='96' rx='19' ry='3.600' fill='#f6d27a'/><ellipse cx='150' cy='96' rx='19' ry='3.600' fill='none' stroke='#e87a60' stroke-width='1.500'/><path d='M158 96l12-14' stroke='#d9dde0' stroke-width='2.400' stroke-linecap='round'/>{}
<path d='M82 106h26q-1 9-13 9t-13-9z' fill='#fffaea'/><path d='M101 106h7q-1 8-9 9 3-4 2-9z' fill='#e0cfb4'/><path d='M84 106q11-9 22 0z' fill='#fff'/><path d='M111 113.500l15-2M111 115.500l15-1' stroke='#8a2f22' stroke-width='1.200' stroke-linecap='round'/>
<path d='M192 106h26q-1 9-13 9t-13-9z' fill='#fffaea'/><path d='M211 106h7q-1 8-9 9 3-4 2-9z' fill='#e0cfb4'/><path d='M194 106q11-9 22 0z' fill='#fff'/><path d='M221 113.500l15-2M221 115.500l15-1' stroke='#8a2f22' stroke-width='1.200' stroke-linecap='round'/>"#, steam(146, 90)), "餐桌上的燈亮著，一鍋熱湯冒著煙，旁邊放著兩碗飯"),
    }
}

/// 一扇亮著的窗。外面是夜裡的牆，裡面是這個分類的房間。
pub fn window(group: &str) -> String {
    let (s, label) = scene(group);
    format!("<svg class='win' viewBox='0 0 360 236' role='img' aria-label='{label}'>
<ellipse cx='180' cy='108' rx='180' ry='108' fill='url(#halo)'/>
<rect x='11' y='11' width='338' height='199' rx='9' fill='#12142c' opacity='.45'/><rect x='12' y='8' width='336' height='198' rx='8' fill='url(#fr)'/><rect x='12' y='8' width='336' height='3' rx='1.500' fill='#fffaf0'/>
<g transform='translate(20 16)' clip-path='url(#open)'>{s}
<path d='M0 0h31q-1 46-11 78t-7 102H0z' fill='url(#cur)'/><path d='M9 0q-1 60-5 180M20 0q-1 50-8 84' stroke='#d9bf94' stroke-width='1' fill='none' opacity='.7'/><path d='M22 68q-8 6-22 8' stroke='#c9503a' stroke-width='3' fill='none' stroke-linecap='round'/>
<rect width='320' height='180' fill='url(#vig)'/><rect width='320' height='180' filter='url(#gr)' opacity='.55'/>
<path d='M236 0h34L196 180h-34zM282 0h12L220 180h-12z' fill='#fff' opacity='.06'/></g>
<rect x='20' y='16' width='320' height='180' rx='3' fill='none' stroke='#6b4030' stroke-opacity='.55' stroke-width='1.600'/>
<path d='M3 203h354v9q0 4-4 4H7q-4 0-4-4z' fill='#f8ecd4'/><rect x='3' y='203' width='354' height='2.500' fill='#fffaf0'/><rect x='10' y='216' width='340' height='6' rx='3' fill='#10122a' opacity='.45'/>
<path d='M305 186q-16-12-13-32 13 8 13 32zM307 186q-3-24 9-40 8 22-9 40zM309 186q4-18 20-22-1 18-20 22z' fill='#3f8f72'/><path d='M307 186q-3-24 9-40-2 22-9 40z' fill='#5fb08c'/><rect x='292' y='184' width='32' height='5.500' rx='2' fill='#e08a62'/><path d='M294 189.500h28l-3 14.500h-22z' fill='#c9684a'/><path d='M314 189.500h8l-3 14.500h-7z' fill='#a54f36'/></svg>")
}

/// 首頁：夜裡的公寓屋頂，幾扇窗亮著。中間 576 寬在手機上也看得完整。
pub fn skyline() -> String {
    let mut r: u32 = 29;
    let mut n = move |m: u32| -> i32 { r = r.wrapping_mul(1103515245).wrapping_add(12345); ((r >> 16) % m) as i32 };
    let mut s = String::from("<svg class='sky' viewBox='0 0 1280 240' preserveAspectRatio='xMidYMax slice' role='img' aria-label='夜裡的公寓，好幾扇窗亮著燈，屋頂上有一隻貓看著月亮'>");
    s += "<circle cx='800' cy='58' r='57' fill='url(#moonh)'/><circle cx='800' cy='58' r='23' fill='#fff1c4'/><circle cx='792' cy='52' r='5' fill='#ecd9a2' opacity='.55'/><circle cx='808' cy='66' r='3.500' fill='#ecd9a2' opacity='.5'/><circle cx='806' cy='48' r='2' fill='#ecd9a2' opacity='.5'/>";
    for i in 0..46 {
        let (x, y, k) = (n(1280), 6 + n(110), n(3));
        if (x - 800).abs() < 40 && (y - 58).abs() < 40 { continue; }
        s += &format!("<circle class='tw{}' cx='{x}' cy='{y}' r='{}' fill='#fff6dc' opacity='.8'/>", if i % 2 == 0 { " t2" } else { "" }, ["0.9", "1.3", "1.7"][k as usize]);
    }
    // 遠景
    let mut x = -20;
    while x < 1280 {
        let (w, h) = (46 + n(60), 70 + n(80));
        s += &format!("<rect x='{x}' y='{}' width='{w}' height='{h}' fill='#3d4480'/>", 240 - h);
        x += w + n(8);
    }
    // 近景
    let lit = ["#ffd98a", "#ffc878", "#ffe6ae", "#ffb86a"];
    let mut x = -40;
    let mut cat = String::new();
    let mut k = 0;
    while x < 1280 {
        let (w, h) = (112 + n(72), 84 + n(70));
        let top = 240 - h;
        s += &format!("<rect x='{x}' y='{top}' width='{w}' height='{h}' fill='#262b4f'/><rect x='{}' y='{top}' width='12' height='{h}' fill='#1e2242'/><rect x='{}' y='{}' width='{}' height='7' fill='#353b6e'/><rect x='{}' y='{}' width='{}' height='2' fill='#4a5190'/>", x + w - 12, x - 3, top - 6, w + 6, x - 3, top - 6, w + 6);
        // 屋頂上的東西
        match k % 4 {
            0 => s += &format!("<path d='M{a} {top}v-22M{b} {top}v-22' stroke='#1a1d3a' stroke-width='2.500' transform='translate(0 -6)'/><rect x='{c}' y='{d}' width='24' height='26' rx='2' fill='#8089b8'/><rect x='{e}' y='{d}' width='8' height='26' rx='2' fill='#5d6596'/><ellipse cx='{f}' cy='{d}' rx='12' ry='3.500' fill='#b4bbe0'/><path d='M{c} {g}h24M{c} {h2}h24' stroke='#5d6596' stroke-width='1'/>", a = x + 26, b = x + 42, c = x + 22, d = top - 54, e = x + 38, f = x + 34, g = top - 44, h2 = top - 36),
            1 => s += &format!("<path d='M{a} {b}v-44M{c} {d}h20M{e} {f}h14M{a} {b}l-9 0' stroke='#14172e' stroke-width='1.600' fill='none'/><rect x='{g}' y='{h2}' width='44' height='24' fill='#2c5560'/><path d='M{i} {h2}l26-10 26 10z' fill='#3f7d86'/><rect x='{j}' y='{l}' width='12' height='14' fill='#ffd98a'/>", a = x + 24, b = top - 6, c = x + 14, d = top - 44, e = x + 17, f = top - 36, g = x + w - 70, h2 = top - 30, i = x + w - 74, j = x + w - 58, l = top - 22),
            2 => s += &format!("<path d='M{a} {b}v-26M{c} {b}v-26' stroke='#14172e' stroke-width='2'/><path d='M{a} {d}q{e} 7 {f} 0' stroke='#9aa0c8' stroke-width='.9' fill='none'/><path d='M{g} {h2}h13l3 4-3 2v13h-13v-13l-3-2z' fill='#e9e4f0'/><path d='M{i} {h2}h11v17h-11z' fill='#e07a52'/><path d='M{j} {h2}h9v9h-9z' fill='#9ccfc4'/>", a = x + 20, b = top - 6, c = x + w - 24, d = top - 30, e = (w - 44) / 2, f = w - 44, g = x + 36, h2 = top - 27, i = x + 62, j = x + 82),
            _ => s += &format!("<rect x='{a}' y='{b}' width='30' height='10' rx='2' fill='#7a4634'/><path d='M{c} {b}q-9-14 2-22 5 10-2 22zM{d} {b}q0-18 10-22 2 12-10 22zM{e} {b}q8-14 18-12-4 12-18 12z' fill='#2f7d62'/>", a = x + w - 56, b = top - 16, c = x + w - 46, d = x + w - 40, e = x + w - 36),
        }
        if cat.is_empty() && x + w > 640 {
            let (cx, cy) = (x + w - 34, top - 6);
            cat = format!("<g transform='translate({cx} {cy})' fill='#12142c'><path d='M-9 0q-3-15 5-20-2-3-2-6l-.5-7 5 3.500q3-1 6 0l5-3.500-.5 7q0 3-2 6 8 5 5 20z'/><path d='M11-2q12 2 11-9' fill='none' stroke='#12142c' stroke-width='3.400' stroke-linecap='round'/></g>");
        }
        // 窗
        let colsn = (w - 30) / 30;
        let pad = (w - 12 - colsn * 30 + 12) / 2;
        let mut y = top + 16;
        while y < 232 {
            for c in 0..colsn {
                let wx = x + pad + c * 30;
                let on = n(100) < 42;
                if on {
                    let col = lit[n(4) as usize];
                    s += &format!("<rect x='{}' y='{}' width='22' height='26' rx='1.500' fill='#12142c' opacity='.5'/><rect x='{wx}' y='{y}' width='18' height='22' rx='1' fill='{col}'/>", wx - 2, y - 2);
                    match n(4) {
                        0 => s += &format!("<path d='M{wx} {y}h8q0 12-8 18z' fill='#fff6e0' opacity='.75'/>"),
                        1 => s += &format!("<path d='M{} {}q-3-7 0-10 3 3 0 10z' fill='#2f6b52'/><rect x='{}' y='{}' width='6' height='4' fill='#8a4c34'/>", wx + 12, y + 18, wx + 9, y + 18),
                        2 => s += &format!("<path d='M{wx} {a}h18M{b} {y}v22' stroke='#8a5a3c' stroke-width='1.300'/>", a = y + 11, b = wx + 9),
                        _ => {}
                    }
                } else {
                    s += &format!("<rect x='{wx}' y='{y}' width='18' height='22' rx='1' fill='#1b1f3e'/><path d='M{wx} {a}l10-10h5l-15 15z' fill='#343a6c' opacity='.6'/>", a = y + 14);
                }
                s += &format!("<rect x='{}' y='{}' width='22' height='2.500' fill='#3d4378'/>", wx - 2, y + 22);
            }
            y += 38;
        }
        x += w + 6 + n(12);
        k += 1;
    }
    s += &cat;
    s += "<path d='M0 96q320 44 640 10t640 6' fill='none' stroke='#14172e' stroke-width='.9' opacity='.55'/></svg>";
    s
}
