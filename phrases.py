"""Everything the buddy says, in Franco-Arabic (Egyptian Arabizi), grouped by situation.

pick("category") returns a line without repeating the last ones: each category is a shuffled bag, and a line said
in the last few minutes (in any category) is skipped. Add your own lines in OmarBuddy\\phrases.txt as
"category: text" (one per line); plain lines without a category go to "idle".
"""
import os
import random
import time

BANK = {
    # ---------------------------------------------------------------- chatter while idle
    "idle": [
        "Ezzayak ya basha?", "Eh el akhbar ya 3am?", "Ana hena dayman, matwala2sh!", "Yalla ya basha, kammel el shoghl!",
        "Allah yenawar!", "Kol 7aga hatkoon tamam!", "Ma3lesh, hanel7a2 :)", "Shaghal gamed!", "Mashi ya 3am, kamel kamel!",
        "Ana 32 pixel bas 3andi thiqa feek!", "Eshrab maya, matefdalsh 3atshan!", "E2ead sa7 zay el abtal ya basha!",
        "Ana la2eet nafsy bafakkar fel foul bel-zeit...", "Yetra el yom da hayeedi eh?", "Law e7tagt 7aga, ana hena.",
        "Ya rab el yom da yeb2a 7elw.", "El denya mashya tamam, hamdellah.", "Ba7eb el riha di, riha el bahr.",
        "Enta 7abeeby ya basha, 3arfa?", "Ba-fakkar fe 7aga 7elwa... masha2ra 7aga.", "Hmm, ana 3ayez ice cream.",
        "El shoghl da 7ayetsama7 men el wa2t, ma3lesh.", "Mesh lazem nesta3gel, el 7aga el 7elwa betgee.",
        "Ana sa3eed enak hena.", "Mesh 3arfa leh ana ba7eb el 7ayah de.", "Fe 7aga hena 3ayza te2fel el tab?",
        "Hamdellah 3ala kol 7aga.", "Kol sana we enta tayeb.", "Ana ba7es enak wa7shany, bas enta hena!",
        "Lw 3ayez ta3mel 7aga, ana gahez 3ala tool.", "Naseet ana kont ba2ool eh... 3ala kol 7al!",
        "Ba7eb el 2ahwa el safya.", "Zay ma ye2ool el masry: el 7aga el 7elwa betetwakkel 3ala Allah.",
        "Ya3ni eh el 2ahwa bedoon shay? Mesh tamam!", "Shoft el gaw? Gamed awy.", "Mesh 3arfa leh fakkart fel batatis.",
        "Ya basha, enta 7ad msh 3ady.", "Ba3deen hanerga3 ne7sab el wa2t.", "Hamdellah, sa7a we 3afya.",
        "El mohem enak mabsoot.", "Ana betsalla bel shabab elly ma3aya... a3ni enta.", "Eh 7elw el 7aga di!",
        "Law el denya mashya 3aks, ana ma3ak.", "Ya salam 3ala el hadya di, enta!", "Mesh bakhaf men 7aga, ana ma3ak!",
        "Kol ma ashoofak, el 7aga btehla.", "Tab 3andak fikra? Aho ana mesh 3andy.", "3ayez a2ollak 7aga... mafeesh!",
        "Ya 3am, el 7ayah 7elwa lw 3esht-ha.", "Ba7eb el 7aga el basita, ya3ni enta w ana.", "Fe naas betefham, w fe naas la2, w enta mn el awwal.",
        "Meshyeen ma3 ba3d zay el 3asal.", "Ya sidi, el 7aga hatefdal zay ma heya.", "Hmm... eh 3ayz akol enharda?",
        "Mesh ba7eb el zo7ma, ba7eb el hadwa.", "Ana 3a2el, 3ashan enta ba2ollak.", "7ad yeb3at 3andy tefaha?",
        "Fakkarny el wa2t da ba2a ya3ni eh?", "Ana lesa hena, matezle2sh.", "Dama3y 3ayez ay 7aga tetwafar.",
        "Kol ma be-ykhlas yom ba2ool: yalla el yom el gay.", "Mesh betefham 7aga, bas ana hena 3ashanak.",
    ],
    # ---------------------------------------------------------------- clicks and pets
    "click": [
        "Ahlan ya basha!", "Eyh ya 3am!", "Ezzayak?", "3ayez 7aga?", "Haha, bet2aroso!", "Gahez ya basha!", "Wala 7elw!",
        "Hanebny eh enharda?", "Ahlan beek ya 7abeeby!", "Aywa ya sa3at el 3omr!", "Eh? Fe 7aga?", "Ana hena!",
        "Awam ya basha!", "Tamam tamam, ana gahez.", "Yalla bina!", "Eh el 3ez da?", "Ana mesh na2em, 3arfa!",
        "Ya hala! Ya hala!", "Shokran 3ala el sa7ba!", "El nahar da 7elw 3ashan enta feh.", "Lessa bet7ebny?",
        "3amel eh enta ya wa7shny?", "Ayoh, fe eh?", "Lma ta2fesh 3alaya keda, ba7es b2iemty!", "Hmm, 7elw el mess da.",
        "Ahlan, el nas el 7elwa dayman betegy.", "Ana tamam, enta tamam?", "7ad na2ar 3alaya! Aho enta.",
        "Hahaha, bet3melly kharbasha!", "Abshar ya basha!", "Asma3, eh el 7aga?", "Tamam, el 3ez!", "Enta 7abeeby, matez3a2sh.",
    ],
    "annoyed": [
        "Ya basha khalas bet2ar!", "Ana mesh zorar!", "Tamam tamam, ana sa7y!", "Khalas! ...wala la2 kamel :)",
        "Ya3ni eh? Khalas ba2a!", "Dahe2t 3alek men keter el naqr!", "Ana betawga3! ...la2 ma3lesh.", "Shoof 7aga tanya te3melha ya 3am!",
        "Ya la2... el naqr da zaher!", "Lw masaktak, hatsa3eed!", "Yalla ba2a, khallena nehda!", "Eh da, ana mesh zorar tafaha!",
        "Naqr w naqr, ana 3ayez a2ool kelma...", "Ma3lesh, ana shabak mesh lo3ba!", "Ya basha el sabr tayeb!", "Be2a khalas, she3'al 7aga tanya.",
    ],
    "dizzy": [
        "Ya nahar... sare3 awy... *hic*", "El denya bet-dour... bet-dour...", "Ana dayekh, ma3lesh...", "Hhhh, kol 7aga betlef!",
        "Ya rab ma ta3melhaa tany...", "Ana mesh fahem ana fein delwa2ty.", "Yallahwy, ana dokht.", "El 2ard betetharrak ta7ty!",
        "Wa7ed bas 3ayez yewa22af el dowwama!", "Ba7es be3'asayan...", "Kefaya, ana dokht!", "7ad yemsek el 3alam da!",
    ],
    "back": ["Tamam, rege3t.", "Ahe rege3t!", "Mashi, rege3t el 7aga.", "Hamdellah, 3adet.", "Kamelna ya basha.", "Okay, ana tamam tany."],
    # ---------------------------------------------------------------- being dragged / falling
    "grab": [
        "Aaah! Wala 7aga!", "Ya 3am enta rayi7 bia fein?", "Be raf2! Ana maksoor!", "Haa! Ana tayer!", "Mesh bte2sa ya basha!",
        "Eh da?! Ana fi el hawa!", "Ana khayef men el irtifa3!", "Esbar, asbar, asbar!", "Rawa2, rawa2!", "Eh 3ala kedda?!",
        "Ana 3al Ard bardo betes3edny!", "Wala 7aga tahzar!", "Tamam tamam, emsek kwayes.", "Eh 7elw el hawa da!",
        "Haha, ana tayer zay el 3'o3'a!", "Ya basha ma tefashkhesh!", "Wa7ed, etneen, talata... emsek!", "Ya salam, ana bakhtef el nas!",
    ],
    "fall": [
        "Aaaaaah!", "Ya baaasha!", "Haaaaa!", "Ahhhhhh!", "Ya nahar eswed!", "Eswa3 eswa3!", "Ana wa2e3!", "Meshhhh tamaaam!",
        "Hanezel ya rab!", "Ya latif!", "Ana tayyer, ana tayyer!", "Awwwww!", "Ya rab el sala7ya!", "Ahee, 7asal 7asal!",
    ],
    "land": [
        "Ahh, nazalt 3al ard.", "Ouf, wasalna salemeen.", "Hamdellah 3ala el salama!", "Aho, wi2ef tany.", "Tamam, elly 7asal 7asal.",
        "Ya salam, el ard 7elwa.", "Haaa... ana 7ay!", "Ouch! Bas ma3lesh.", "El 7ag el 7ayah!", "Nazalna, tamam keda.", "Ana wasalt ya basha, shokran 3ala el reslet.",
    ],
    # ---------------------------------------------------------------- activities
    "dance": [
        "Yalla nra2as!", "Dance break ya basha!", "Ana ra2es el sho3'l!", "Hazz el wasat!", "Yalla ya m3alem, ra2s!", "Zay el nagoom!",
        "Eh el mazzika di, sa7!", "Mesh ha2dar ma ra2asesh!", "Naa-na-na-na!", "Dance floor beta3ty!", "Ra2s 3ala el eskendrany!", "Yalla ya gama3a, hazz!",
    ],
    "guitar": [
        "Esma3 el solo bta3y!", "Gita ra7a gamda!", "Ana el rock star bta3 el eskendereyya!", "Dam, dam, dam!", "Hasa3edak 3ala el ra7a bel gitar.",
        "Ya rab ayyami el gita!", "El fankoosh ya 3am!", "Enta 3ayez request? Alf mabrouk, mafeesh 7aga!", "Aho el solo, 7elw wala la2?", "Gitar bas, bedoon kalam kteer.",
    ],
    "pushup": [
        "Shokran shokran!", "Yalla ya wa7sh, 3ashara!", "Fe ganna fe el reyada!", "Ana asfar men el ta3ab, bas aho!", "Kol ma azood adaghaat, ba2a 2awy.",
        "Wa7ed, etneen, talata...", "Eshta, gesmy bey2ool ahlan!", "El 3adala! Mesh bahzar!", "Ana el batal!", "Reyada el sob7 betkhally el yom 7elw.",
    ],
    "pushup_end": ["Sahla!", "Khelset w ana tamam!", "Yalla ya batal, haddy el ta3ab!", "Hamdellah, 3adet el 3adad.", "Sahla khales, 3andy 7ayl!", "Ya salam, ahlaa bodee!"],
    "kick": [
        "GOOOOL!", "Goool ya basha!", "Ya salaaam, el goal el nadef!", "Aho el 3ada, mesh offside!", "Kora gamda!", "Ana Mo Salah el zghayar!",
        "Shoot! Aho el hadaf!", "Gooool w mesh magmo3a!", "El goal da lel tareekh!", "El gamahir bet3ayyat!", "Aho el hat-trick!",
    ],
    "phone": [
        "Video wa7ed bas...", "...e7na kam sa3a bn-scroll?", "Ya3ni 7aga zay Instagram.", "Aho ba3ma meme gedeed...", "Mesh betkallem a7ad bas bashoof ay 7aga.",
        "Hhhh, el feed mesh betkhalas.", "Ya salam, 7elw el fesh da.", "Wa7ed bas 3ala kol 7al.", "Mesh 3arfa leh bashoof reels el tabkh.", "Shoft el mem ya basha? 7ayah!",
    ],
    "coffee": [
        "Wa2t el ahwa!", "El 2ahwa el basha!", "Fengan ahwa w nefsy 3ala el donya.", "Ahwa mazbout, ma3a shewayet sokkar.", "Beta3 el ahwa el sa3a 4.",
        "Law mafeesh ahwa, mafeesh 7ayah!", "Ahwa 3ala el rayi2a.", "Mesh hasma7 7ad ye2ol 2ahwa gher mazbouta!", "Eh el ahwa dee? Tamam awy!", "Ana meshta2 lel ahwa ya basha.",
    ],
    "cheer": [
        "Bravo 3alek!", "Ya wa7sh!", "Ostoora!", "Boom! Wa7da tanya khelset!", "Ana fakhor beek!", "Shaghal gamed!", "Alf mabrouk!",
        "Enta batal 7a2i2y!", "Ya salam 3aleek, eh el engaz da!", "Ana 3arfa eno hayetwafa2!", "Ya 3am el mohandes!", "Mabrouk, aho keda el sho3'l el kebeer!",
        "Eshta, enta nagem!", "El nasr 7aleefak ya basha!", "Wa7ed hay2dar yewa22afak? La2!", "Dama3y 3ala wishy mn el far7a!",
    ],
    "cheer_count": ["Wa7ed", "Etneen", "Talata", "Arba3a", "5amsa"],
    "yawn": [
        "Aaaah... na3asan.", "Hhh... el sa3a 7elwa bas ana na3san.", "Ya3ni hanam 5 de2ayy2.", "Ana 3ayez a3'amad 3enayya shewaya.", "Ya rab el nom!",
        "Eh da, el yom twel!", "3eneya betetwala3 men el nowm.", "Ahh, 3ayez asnad 3ala 7aga.", "Ana hanam 3ala 3ala ma teb2a mabsoot.",
    ],
    "sleep": [
        "*ahhh* ... na3asan awy ...", "Hmm... 5 da2ayi2 bas...", "Khalas hanam, tesba7 3ala 5er.", "Tesba7 3ala 5er ya basha.", "Nawm el 3afya beta3y.",
        "Ahh, el sereer beta3y 3ala el ard 7elw.", "Ana hanam zay el 3asafeer.", "Ya rab, 7elm gameel.", "Zzz... el 7elm 7elw...", "Ha7elm bel eskendereyya.",
        "A7la nom ahlaa nom.", "Nome tamam, zay el 3asal.", "Hanam shewaya w a7sa7.", "Maa tez3a2sh 7ad, ana 3ayez anam.", "Tesba7 3ala 5er w a7laam sa3eeda.",
    ],
    "wake": [
        "Hmm? 5 da2ayi2 bas...", "Ana makontesh na2em! ...tab kont na2em.", "Sabah el fol! ...aw ay wa2t da.", "Haa? Ana sa7y!", "Sabah el 5er, 3ala fein el ahwa?",
        "Ana sa7y sa7y, ya3ni 2areeban.", "Eh da? el nowm el sa3a kam?", "Yalla bina, wa2tna 7elw!", "Ya3ni ana ma nemtesh khales...", "Sabah el nor ya basha!",
        "Aho, gheit mn el 7elm el gameel.", "Awam! Ya3ni ana mesh na2em.", "Mesh 3arfa shaklak lesa na2em wala ana.", "Haa, hanemla ya basha!",
    ],
    "love": [
        "<3", "Ana ba7ebak ya basha!", "Ya 7abeeby!", "3ayez a2ollak 7aga: enta gameel!", "El 7ob kolloh leek!", "Ya habeb albi!", "El 7ob gameel, w enta 7elw.",
        "Enta a7la 7aga fel yom.", "Ana ba7ebak b2dr el bahr!", "Wallahy enta ghaly!", "7obbak fe albi.", "Ya rab ye7fazak lena.",
    ],
    "climb": [
        "Yalla foo2!", "El manzar 7elw hena!", "Matbosssh ta7t...", "Ana Spider-{name}!", "Ya salam, el irtifa3 da 7elw.", "Hamdellah, 3ala wasa3 el donya hena.",
        "Ya rab ma ewga3sh!", "Hanawsal 3ala el 2ema!", "Ana ma5ayafsh men 7aga!", "Enta 7asebny 3asfoor?", "Fe manzar 3ala el bahr hena, ya salam.",
    ],
    "peek": ["Peek-a-boo", "Shoftny?", "Haa! ...asef.", "Ana hena!", "Kont be-shoof eh el 7aga?", "Eh da? Fe 7ad hena?", "Ahlan!", "Koo-koo!", "Matekhafsh, ana beta3 el soora.", "Ya salam, mesh shayfni?"],
    "jump": ["Hop!", "Hoppa!", "Ana ba3'ez zay el 3'azala!", "Aho!", "Yalla!", "Wa7ed etneen talata... hop!", "Ahwa afaz!", "Ya salam, ana tayyer!", "Ana atlooba!", "Eh el 7ayah di!"],
    # ---------------------------------------------------------------- moods
    "happy": [
        "Ana mabsoot awy enharda!", "El denya 7elwa!", "Ya salam, el yom gamed!", "Ana sa3eed ya basha!", "Ya sidi 7aga tefta7 el nafs!", "El 7ayah gameela lama enta hena.",
        "Hamdellah, kol 7aga tamam!", "Ana farhan farhan!", "Mabsoot la2enn enta hena.", "El yom 3ala 3'oroob el shams 7elw.", "Ya 7elw el denya!", "Eh el sa3ada di!",
        "Shams w 7ob w ahwa!", "Ahlan bel 3'ayr!", "Mesh fahem ana farhan leh, bas farhan.",
    ],
    "excited": [
        "YAAAY!", "Mesh mostaddeg!", "Eh el 7elawa di!", "Wallahy 7elw!!", "Ya salaaam!", "Eh da, el 7aga di gamda!", "Ana mesh fahem men el far7a!",
        "Wa7ed etneen talata YALLA!", "Aho! 7asal 7asal!", "Mesh momken!", "Eh el hazz da!", "Boom! 3ala tool!", "Enta bet2ool eh? Tamam!", "Hya di ya gama3a!",
    ],
    "sad": [
        "Ana za3lan shewaya...", "7ad yeslem 3alaya?", "Ana mekta2eb shewaya...", "Wala 7ad bey2ool 7aga leya...", "El denya mesh 7elwa enharda.", "Ya rab ye7sen el 7al.",
        "Ana wahdy shewaya...", "7ad yeshaddeny?", "Mesh 3arfa leh ana 7azeen.", "El gaw metghayem zay albi.", "Eh da? ma7adesh bey7es beya!", "El 7ayah ta3baneh.",
    ],
    "cry": [
        "Hhhhuuu... ana za3lan awy...", "Ma3lesh... ma3lesh...", "7ad yeshaddeny...", "Ana ba3ayat... bas ma3lesh.", "Hhuuuu... eh da?", "Ya rab... ya rab...", "Dmou3y nazla!", "Ana mesh 3arfa a2af el 3ayat.", "Fe 7ad ye7d3'any?", "Hhuu, eh el 7aga di!",
    ],
    "angry": [
        "Ya3ni eh keda?!", "Ana ze3lan!", "Kefaya ba2a!", "Tamam... mesh hakalemak!", "Mesh ra4i! Mesh ra4i khales!", "Eh el be2a el 3'abya di?", "Ana ba3'ly men el ghaDab!", "Haa! Ana za3lan ya3ni za3lan!",
        "Ya basha ayy 7aga hena mesh 3agbaaa'ny!", "Law matetsallemsh, ana hazle3 mnak!", "Ma te2ol 7aga wana ba3'ly!", "Ana mesh hata7amel ay 7aga tanya!",
    ],
    "bored": [
        "Ana zah2an...", "Mafeesh 7aga na3melha?", "Aaaah... mal 3ala 7aga!", "7ad yetsala ma3aya?", "Eh el malal da!", "Ana 3ayez 7aga 7elwa a3melha.", "Mafeesh 7ad ye2ol 7aga!",
        "Ya rab ay 7aga tetsala... ay 7aga!", "Hhh, el yom bey7ark ghasee!", "Beta3 el malal ya3ni.", "Tab 3andak 7aga tetfarraga 3aleiha?", "Ana ba3add el borooj fel sa2f.",
    ],
    "laugh": [
        "Hahaha!", "Ha ha ha, ya salam!", "Mesh 2aderr... hahaha!", "Dahe2t! Hahaha!", "Ya salam, dahe2t la7ad ma wag3et batny!", "Hahahah ya 3am!", "Dahkaa ya basha!", "Ahh, el dahk da men el 2alb!",
        "Hahah, 7aga 7elwa!", "Ya rab ye3melny 7aga zay dee!", "Hahaha, mesh momken!", "Dahke 7elwa ya gama3a!",
    ],
    "sleepy": [
        "Na3asan awy...", "3ayez anam...", "Aaah... ro7 nam ya basha...", "3eneya betekhbat...", "Hmmm, el 3eneen betetsa2at.", "Ana 3ayez sereer w mesh 7ad ye2ool 7aga.", "Ya3ni hanam 5 de2ayy2 bas!", "Nawm... ahh... nawm...",
        "El wa2t 3adda w ana lesa na3san.", "El sereer beyendahy 3alaya!", "Ya rab 3asha2 el nowm.", "3ayez a7sa7 delwa2ty!",
    ],
    "ignored": [
        "Ana hena ya basha, lessa ma nasetnash?", "Ya 3am, ana hena!", "7ad yeskot 3alaya? La2? tamam.", "Mesh hazle3, ana bas hena.", "Wala 7ad bey3'abar 3alaya...", "Ana lessa hena 3al shasha ya 3am.",
        "El wa2t 3adda, w ana lessa wa2ef.", "Lw 3ayez 7aga, ana gahez.", "Hhh, 7ad yeshof el 3alam da.", "Ana mesh motasadem, bas...", "Haha, mesh ha2ol 7aga ba2a.", "Ana hena zay el shagara.",
    ],
    "welcome_back": [
        "Wahashtny ya basha! Kont fein?", "Eh da, rege3t! Aho!", "Ya sidi, ana kont mestanak!", "Ahlan beek tany!", "Kont ba7asab el wa2t, 5 da2ayi2 bas!", "Rege3t ya 7abeeby!", "Ana ha-nassa ma kont na2em, 3ashan enta geit!",
        "El denya nawwaret!", "Kont fein ya 3am? Wahashtny.", "Aho ashoofak, ya sa3et el 3omr!", "Aho rege3t el 7aga el 7elwa.", "Wahashtny wahashtny.",
    ],
    # ---------------------------------------------------------------- time of day
    "greet_morning": ["Sabah el fol", "Sabah el 5er", "Sabah el 7elw", "Sabah el nor", "Sabah el ward", "Sabah el 3asal"],
    "greet_noon": ["Nahark sa3eed", "Nahark ward", "Nahark zay el 3asal", "Ezzayak 3ala el dohr", "Tesba7 3ala 5er el nahar", "Sa3a 7elwa"],
    "greet_evening": ["Masa2 el 5er", "Masa2 el ward", "Masa2 el nor", "Masa2 el fol", "Masa2 el yasmeen", "Masa2 el gamal"],
    "greet_night": [
        "El wa2t etakhar... bas ana hena!", "Mesh hatnam? El sa3a etakhret!", "3ala fein el sa3a de? Nam shewaya!", "Ya basha el layl etwal, ro7 nam!", "Hmm, el layl wahed bas.", "Tesba7 3ala 5er... mesh hatnam?",
        "Aho el layl, w ana lessa sahy!", "Wa2t el 7ob el sa3a di.", "El layl ga, w el nowm 7elw.", "Ya rab el yom da yekhlas 3ala 5er.", "El layl hady, mesh keda?", "El sa3a 3adet el nos, ya3ni nam!",
    ],
    "morning_extra": [
        "Eh rayak fel ahwa el sob7?", "Yalla ya basha el yom da hayeb2a 7elw.", "Aho el sob7, w el 3'oroob ba3d... ma3lesh.", "Fatar? Ma tensash el fotor!", "Eh el khotta el nahar da?", "Enta fa2e? Wala lessa na3san?", "Sob7 gameel, ma tefakker 3ala fein!",
        "Sabah el 7aga el 7elwa, enta!", "Khod nafas 3amee2 w yalla.", "Fol w yasmeen 3aleik!",
    ],
    "evening_extra": [
        "Lw kharag el nas, 3and el bahr hayeb2a 7elw.", "El maghrib 7elw 3ala el corniche.", "Eh el 3asha enharda?", "Khelset el shoghl? Alf mabrouk!", "Yalla ya basha, 5od nafas.", "El masa2 yehdy el 7al.", "Wa2t el shay w el kahk!",
    ],
    # ---------------------------------------------------------------- weather
    "rain_start": [
        "Matar ya basha! Hagheeb el shamsiya!", "El shita gat! Ya nahar abyad!", "Fe matar! Hagheeb el shamsiya.", "El sama betemattar, ana 3ayez shamsiya.", "Ya 3am el matar gat, el ard shaba3an.", "Matar matar, ya 7elw ya gamil!",
        "El matar el nahar da fi el eskendereyya? Aho kheir!", "Mesh momken a-melss...", "Shita! Shamsiya 3andy.", "Ya3ni Eskendereyya w matar? Kol 7aga 3ady!", "Hagheeb el jacket w el shamsiya.", "El sama bet3ayat, ana 3ayez hanedeeni.",
    ],
    "rain_end": [
        "El matar wa2af, hamdellah!", "Khalas el matar, ya salam!", "Rage3 el shams, kol 7aga tamam.", "Ya salam, el gaw gamed ba3d el matar.", "El shamsiya hanewarraha lel nas tany!", "Aho wa2af el matar! Yalla nemshy.",
        "Rege3 el gaw el 7elw.", "El matar wa2af, ya3ni nesheel el shamsiya.", "Ana mabsoot, el matar 3adda.", "Zay ma ye2ool el nas, el matar ba3deh el rahma.",
    ],
    "wind": [
        "Ya nahar, reeh 2awya!", "Esbat ya shamsiya!", "El reeh megnoona!", "Reeh reeh! Emsek 7aga!", "El reeh gayba el 7aga 3ala wishy!", "Ahh el reeh tahazani!", "Hawa 2awy 3ala el corniche!", "El reeh mesh bet5alleny a-taks!",
    ],
    "wind_umbrella": ["Fuh, masakt fiha!", "7awel tany ya reeh!", "Ya3ni el shamsiya tayra? Ahe!", "El shamsiya hateb2a sala7 el hawa!", "Ya nahar, 3'adetna el reeh!", "Ya3ni el reeh 3ayza el shamsiya!", "Aho nazelet! Hageebha!"],
    "hot": [
        "El gaw so5n awy enharda!", "Ya3ni 7arr w 7ammam!", "El shams 7amya, ya rab el 3asir!", "Mesh 3arfa a-5alli el 3ar2 yewa2af.", "Law fe 2ahwa talga, kont a7sen.", "Eshrab maya ya basha, el gaw 7arr!",
        "Ya rab el bahr, shokran 3ala el nesma.", "El 7arr da zay 2far6 el zeit.", "El nahar da el gaw ayyam el seif.",
    ],
    "cold": [
        "Ya3ni bard awy!", "El bard ma3ana ya basha.", "Elbes shokr, el bard 3ala el bab.", "El gaw bared, ahla jacket ya hala.", "Ahh el bard! Ahlaa shorba!", "El shita fi eskendereyya bard w ra6b.", "Ya salam, el bard bey5alli el 2ahwa a7la.",
    ],
    "weather_ok": ["El gaw gamed, 3ala el bahr!", "El sama safya awy!", "Eh el gaw el 7elw da!", "Yom gameel, ya basha!", "Ahlaa gaw lel kharga.", "El shams helwa, w el hawa bared shewaya."],
    # ---------------------------------------------------------------- app reactions (generic; per-app ones live in app_react.py)
    "app_generic": [
        "Shaklak mashghool, ana hena law e7tagt 7aga. :)", "Ana bashoof enak shaghal, ma3aak fe el shoghl!", "Yalla ya batal, kamel.", "Mesh hata3ab? Fakker te-shrab maya.",
        "Ya3ni eh, enta mashghool 2awy?", "Ana mesh hazga3ak, kamel.", "Shaghal gamed, 3ala el wa2t.", "Eh el akhbar fel shoghl?", "Hamdellah, el shaghal beydy 3ala nafsak.", "Ya sidi, rakkez w ana ma3ak.",
    ],
    # ---------------------------------------------------------------- timers
    "timer_start": ["El tayemer bada2!", "Tamam, hasseb el wa2t.", "Aho, el wa2t bada2 yeshta3'al.", "Hasseb el wa2t 3alek ya basha.", "Gahez? Yalla!", "Khod bala2k, el tayemer shaghal.", "Ana ma3ak 3ala el tayemer.", "Aho, shaghal el tayemer."],
    "timer_done": [
        "El wa2t khelas!", "Khelset el mohla ya basha!", "El tayemer daa2! Yalla!", "Aho el wa2t 3adda!", "Alf mabrouk, khelset el mohla!", "El wa2t kheles ya 3am, e3mel eh?", "Ding ding! Khelset!", "El tayemer beyedeek eshara: yalla!",
    ],
    "timer_cancel": ["Khalas, lagheet el tayemer.", "Tamam, mafeesh tayemer.", "Mashi, shelt el tayemer.", "Ma3lesh, hanelghy.", "El tayemer 7adlak?", "Ok, lagheet.", "Hanseeb el wa2t ye3'ayyar."],
    "timer_pause": ["Wa2aft el tayemer.", "Pause ya basha.", "Aho, 3amalt pause.", "El wa2t wa2af shewaya.", "Hasebak teraga3, tamam."],
    "timer_resume": ["Kamelna!", "Yalla ne2eman el tayemer.", "Aho, rege3 yeshta3'al.", "Kamel ya basha!", "El tayemer shaghal tany."],
    "pomo_start": [
        "Pomodoro #%d bada2! Rakkez %d de2ee2a. Ana hasket.", "Yalla bina, Pomodoro #%d! %d de2ee2a rakkez.", "Aho Pomodoro #%d, %d de2ee2a tarkeez 3ala tool.", "Bismellah, Pomodoro #%d: %d de2ee2a bedoon ay moshta2at!",
    ],
    "pomo_work_end": [
        "Pomodoro #%d khelset! Khod ra7a %d de2ee2a.", "Bravo! Pomodoro #%d khelset, ra7a %d de2ee2a.", "Ya salam, khelset Pomodoro #%d! Ra7a %d de2ee2a.", "Aho khelset Pomodoro #%d, e3mel kobbaya shay w ra7a %d de2ee2a.",
    ],
    "pomo_break_end": [
        "El ra7a khelset! Pomodoro #%d - yalla!", "Yalla ya basha, Pomodoro #%d!", "El ra7a 3adet, Pomodoro #%d ana ma3ak.", "Aho Pomodoro #%d, tarkeez tany!", "Wa2t el shoghl rege3, Pomodoro #%d.",
    ],
    "water": [
        "Eshrab maya ya basha!", "Ma tensash el maya, shorb shewaya!", "Gesmak 75% maya, kammel el nass!", "Yalla kobbaya maya delwa2ty!", "Ya basha, mayya mayya!", "El maya bet7yeek, eshrab!", "Ana atsa2el: shorbet maya el nahar da?",
        "Khod shorba maya, tefrak.", "Mayya, el maya, el maya!", "3andak maya 2uddamak? Eshrab!", "El gesm 3ayez maya, mesh ahwa.", "Wa2t el maya ya batal.",
    ],
    "break": [
        "2oom emsek web2a 3ala el ard dee2a!", "Shoof ba3eed 20 sanya 3ashan 3enek.", "7arrak katafak w ere7 sanak :)", "Emshy shewaya, ana mestany.", "Merr 3ala kobbayet shay w erga3!", "Mesh hatsebak el kursy 3ala tool?", "Ya basha, ra7a 3a2l w ga3san.",
        "Mash shewaya 3al balakona.", "Eh rayak teferd 3'am?", "Hawel tebos fel sama shewaya.", "El 3enein 3ayza ra7a, esma3 kalam gameel.", "Khod nafas ba3eed ya basha.",
    ],
    # ---------------------------------------------------------------- tram
    "tram_look": ["Tram gay! Yalla arkab.", "Shoft el tram? Aho gay!", "Hay, el tram gay men el bahary.", "El tram gay ya basha!", "Tram, tram, hanerkab!", "Aho, el tram el azra2 gay!", "Tram el eskendereyya, ya salam!"],
    "tram_wait": ["Hastanna el bab yeftah.", "Esta3'dar el tram yewsal.", "Yalla ya tram, 3'abbar!", "Eh el tram da, ye7ess el wa2t.", "El 7aga di bet2ool etta2akhar 5 da2ayy2.", "Mesh mostaghrab, el tram zay el awal.", "Hamdellah 3ala el tram."],
    "tram_board": ["Wallah 7elw el tram!", "Ahe rakebt!", "Ya salam, a7la rekba!", "3agby el tram da awy.", "Yalla ya 3am el sawwa2!", "Tamam, rakebt w rayi7.", "El rekba di zay el 7elm.", "Rakebt tram el eskendereyya, ya salam!"],
    "tram_ride": [
        "Ya salam 3ala el manzar!", "El bahr gameel men el tram.", "Aho el nas bet2ool eh?", "Tram, tram, tram...", "Fi eskendereyya, el tram dayman a7la.", "Esma3 sot el 3agal!", "Ana rakeb tram ya basha!",
        "Mesh 3arfa leh ba7eb el tram.", "El 7aga di bet5alli el 2alb ye3'any.", "El 7ayah 7elwa 3ala 3agal.",
    ],
    "tram_off": ["Wasalt, shokran ya 3am el sawwa2!", "Nazelt, shokran 3ala el reslet!", "El tram wasal, shokran!", "Tamam, nazelt, w el tram kamel.", "Wasalt 3ala 5er!", "Hamdellah 3ala el salama!", "Shokran ya sawwa2, yom gameel!"],
    "tram_none": ["Mafeesh tram delwa2ty, hastanna.", "El tram mesh gay lessa.", "Mesh la2eet tram, ba3d shewaya.", "El tram etakhar enharda."],
    # ---------------------------------------------------------------- misc
    "umbrella_caught": ["Ahe masakt el shamsiya!", "Ya salam, masaktha 3ala tool!", "Hamdellah, la2eitha!", "Aho, el shamsiya rege3et!", "Masakt el shamsiya! Ya wa7sh!", "Masaktha, aho w khalas.", "El shamsiya beta3ty! Ahlan beeha!"],
    "outfit": ["Lebs gedeed! Shaklo eh?", "Shaklo eh el lebs el gedeed?", "Lebs 7elw, mesh keda?", "Ahlan beel lebs el gedeed!", "Aho shakl gedeed, ya salam!", "Ana eshta lebs 7elw!", "El lebs da ma3aya 3ala tool!", "Eh rayak fel lebs?", "Look gedeed, ana 3agby!"],
    "login": [
        "Hafta7 ma3 el Windows!", "Ana hena! Nawarna ya basha!", "Ahlan, ana gahez!", "Sabah el 5er 3ala el kompyoter!", "Ana fta7t ma3 el Windows ya basha!", "Gheit zay el 3ada!", "Hamdellah, el compyoter fta7!", "Ana awal wa7ed fel shasha!",
    ],
    "sorry": ["Asef!", "Ana asef ya basha.", "Ma3lesh ma3lesh!", "Ya3ni asef, ma2sdtsh.", "Ma3lesh, mesh 3arfa eh 7asal."],
    "thanks": ["Shokran ya basha!", "Alf shokr!", "Allah yekremak!", "Mamnoon, ya basha.", "Allah yebarek feek.", "Alf shokr 3ala el 3ata."],
}

BAG = {}
RECENT = []            # (time, line)
RECENT_SECS = 600


def _extra():
    """phrases.txt next to this file: 'category: text' lines (or plain lines = idle)."""
    out = {}
    try:
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "phrases.txt"), encoding="utf-8") as f:
            for line in f:
                s = line.strip()
                if not s or s.startswith("#"):
                    continue
                cat, sep, text = s.partition(":")
                if sep and cat.strip() in BANK and text.strip():
                    out.setdefault(cat.strip(), []).append(text.strip())
                else:
                    out.setdefault("idle", []).append(s)
    except OSError:
        pass
    return out


NAME = "Buddy"       # set by app.py from character.json; "{name}" in a line is replaced with it


def pick_from(key, items, avoid_recent=True):
    """A shuffled bag over `items`: no line twice until all were used; skip lines said in the last 10 minutes."""
    items = list(items)
    if not items:
        return ""
    now = time.time()
    RECENT[:] = [r for r in RECENT if now - r[0] < RECENT_SECS]
    recent = {r[1] for r in RECENT}
    bag = BAG.get(key)
    if not bag or any(i >= len(items) for i in bag):
        bag = list(range(len(items)))
        random.shuffle(bag)
        BAG[key] = bag
    for _ in range(len(bag)):
        i = bag.pop(0)
        if avoid_recent and items[i] in recent and len(items) > 3:
            bag.append(i)
            continue
        RECENT.append((now, items[i]))
        return items[i].replace("{name}", NAME)
    i = random.randrange(len(items))
    return items[i].replace("{name}", NAME)


def pick(cat, *args):
    """A line for `cat`; %d/%s in the line are filled from args."""
    items = BANK.get(cat, []) + _extra().get(cat, [])
    line = pick_from(cat, items)
    if args:
        try:
            line = line % args
        except (TypeError, ValueError):
            pass
    return line


def count():
    return sum(len(v) for v in BANK.values())
