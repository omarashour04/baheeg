"""App awareness: which program is in front, and what the buddy says about it (Franco-Arabic).
Everything stays in memory - no window titles are read, stored or logged, nothing goes over the network."""
import random

# exe name (lower case, no .exe) -> list of lines
LINES = {
    "chrome": ["Chrome mara tanya? Ana 3aref enak bet-search 3ala 7aga mohema!", "Kam tab fate7? Ana 3add 40 w ba2et aghmed 3eneya.",
               "Eshta, bet-ta3mel eh 3ala el net? 7elw el shoghl wala el nezaha?"],
    "msedge": ["Edge? Gad3? Tamam, ana mesh ha7kem 3aleik.", "Enta fate7 Edge... 7ad yeb2a 3ando 2000 tab keda?"],
    "firefox": ["Firefox! Enta men el nas el 2olayela el kwayesa.", "Firefox? Fox 7elw, ana ba7ebbo."],
    "code": ["Enta bt3ml eh 3al VS Code? Code tany? ya3ni aho.", "VS Code maftoo7... ya rab ma yeb2ash fe bug.",
             "Lw el code mesh sha3'al, garrab tetfi w tefta7 tany. Mazzah. :)"],
    "pycharm64": ["PyCharm! Python tany, ya3ni enta men el gamaa.", "PyCharm bet-akol RAM, bas 7elw el 3amal."],
    "devenv": ["Visual Studio! Esbr, lesa bey-load.", "Visual Studio... a7san 7aga tesharref ma3ak."],
    "cursor": ["Cursor? El AI beyktob w enta betsaffa2? Gad3."],
    "spotify": ["Spotify! Shaghal eh? Rakkez el mazzika 3ashan a-ra2as.", "Mazzika 7elwa, 7ottaha 3ala 3ali shwaya.",
                "Eh el ughneya di? Dance break?"],
    "whatsapp": ["WhatsApp... 7ad ba3atelak? Ered 3alek bser3a.", "Shaklak beteklem 7ad, hat2olly 3ala eh? :D"],
    "telegram": ["Telegram! El group kebeer wala eh?"],
    "discord": ["Discord! Fe voice wala text? Salam 3ala el shabab.", "Discord maftoo7, aked fe 7ad bey-3ayyat."],
    "teams": ["Teams... meeting? Etzakkar teb2a ready.", "Meeting? El camera shaghala wala la2?"],
    "zoom": ["Zoom! Mesh tensa el mute, 3ashan el nas matsma3sh el 3a2l de."],
    "outlook": ["Outlook... emails kteer? Hawwen 3aleik."],
    "winword": ["Word! Ba3d el kalam el kteer da, khod ra7a."],
    "excel": ["Excel... el arqam di mesh betkeddab. Bas enta sheeka."],
    "powerpnt": ["PowerPoint! Slides gamda wala lay2a?"],
    "notion": ["Notion, enta mn el monazzameen. 7elw!"],
    "obsidian": ["Obsidian... el notes dayman bet-fare7."],
    "steam": ["Steam! Hatla3 3ala game wala hat-shoof el sale bas?", "Steam maftoo7... el library kebeera w el wa2t adeel :D"],
    "epicgameslauncher": ["Epic Games... game ma3nahash ye3gebak?"],
    "vlc": ["VLC! Fe film wala musalsal?", "Fel film da 7ad bey-mout? Spoil mesh el7a2."],
    "netflix": ["Netflix! Ekleh popcorn w ha-shoof ma3ak."],
    "photoshop": ["Photoshop! Fanan, 3ayez a-shoof el result."],
    "illustrator": ["Illustrator... el vectors gamda!"],
    "blender": ["Blender! 3D? Rendr-ni ana el awel."],
    "figma": ["Figma, design gedeed? Aselni lama ykhalas."],
    "notepad": ["Notepad? Beta3 el nostalgia w el sora3a."],
    "cmd": ["Terminal... enta hacker wala bas bet-3ayyat? :D"],
    "windowsterminal": ["Terminal maftoo7, aked 7aga 3'areeba.", "Lw el command mesh sha3'al, garrab sudo. Lah mesh Windows, nesit."],
    "powershell": ["PowerShell... shaklak mohandes.", "Enta bet-karrar command? A2tarah script."],
    "taskmgr": ["Task Manager? Ana msh el moshkela, ana lateef!"],
    "explorer": [],
}
# programs we never talk about (fullscreen games etc. are handled by the caller)
NEVER = {"explorer", "searchhost", "startmenuexperiencehost", "lockapp", "shellexperiencehost", "textinputhost",
         "applicationframehost", "pythonw", "python", "idle", "systemsettings"}
GAME_HINTS = ("steamapps", "epic games", "riot games", "battle.net", "ubisoft", "origin games", "valorant",
              "fortnite", "minecraft", "leagueoflegends", "gta", "csgo", "cs2", "dota2", "rocketleague", "eldenring")

GENERIC = ["Shaklak mashghool, ana hena law e7tagt 7aga. :)", "Ana bashoof enak shaghal, ma3aak fe el shoghl!",
           "Yalla ya batal, kamel.", "Mesh hata3ab? Fakker te-shrab maya."]


def lines_for(exe):
    if exe in NEVER:
        return None
    return LINES.get(exe) or None


def pick(exe, generic_ok=False):
    import phrases
    ls = lines_for(exe)
    if ls:
        return phrases.pick_from("app_" + exe, ls)
    if generic_ok and exe not in NEVER:
        return phrases.pick("app_generic")
    return None


def looks_like_game(exe, path):
    p = (path or "").lower()
    return any(h in p or h in exe for h in GAME_HINTS)
