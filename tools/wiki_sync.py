"""Copie les pages de docs/ de la branche dans le clone local du wiki, en convertissant les liens (comme la mise à
jour « depuis docs/ » précédente). Usage : python -I wiki_sync.py DEPOT WIKI"""
import re, sys, os
depot, wiki = sys.argv[1], sys.argv[2]
PAGES = {
 'GUIDE.md': 'Guide', 'GUIDE.en.md': 'Guide-EN', 'GUIDE.de.md': 'Anleitung', 'GUIDE.es.md': 'Guia', 'GUIDE.pl.md': 'Poradnik',
 'TEXTURES.md': 'Textures-HD', 'TEXTURES.en.md': 'HD-Textures', 'SETTINGS.md': 'Reglages', 'SETTINGS.en.md': 'Settings',
 'MODS.md': 'Mods', 'MODS.en.md': 'Modding', 'TECHNIQUE.md': 'Technique', 'TECHNIQUE.en.md': 'Technical',
 'ANALYSE.md': 'Analyse-du-jeu', 'ANALYSE.en.md': 'Game-analysis', 'ROADMAP.md': 'Feuille-de-route', 'ROADMAP.en.md': 'Roadmap',
 'AVEC_RECOMPLAUNCHER.md': 'RecompLauncher', 'AVEC_RECOMPLAUNCHER.en.md': 'RecompLauncher-EN',
}
RAW = 'https://git.linkatplug.be/linkatplug/DoubleTroubleRecomp/raw/branch/main/'
SRC = 'https://git.linkatplug.be/linkatplug/DoubleTroubleRecomp/src/branch/main/'
def lien(m):
    texte, cible = m.group(1), m.group(2)
    if re.match(r'^(https?:|mailto:|#)', cible):
        return m.group(0)
    fichier, _, ancre = cible.partition('#')
    base = os.path.basename(fichier)
    if fichier.startswith(('../', 'docs/')) or '/' not in fichier:
        if base in PAGES and (fichier == base or fichier == 'docs/' + base):
            return f'[{texte}]({PAGES[base]}' + (f'#{ancre}' if ancre else '') + ')'
    chemin = os.path.normpath(os.path.join('docs', fichier)).replace(os.sep, '/')
    return f'[{texte}]({SRC}{chemin}' + (f'#{ancre}' if ancre else '') + ')'
for doc, page in PAGES.items():
    t = open(os.path.join(depot, 'docs', doc), encoding='utf-8').read().replace('\r\n', '\n')
    t = re.sub(r'src="(images/[^"]+)"', lambda m: f'src="{RAW}docs/{m.group(1)}"', t)
    t = re.sub(r'!\[([^\]]*)\]\((images/[^)]+)\)', lambda m: f'![{m.group(1)}]({RAW}docs/{m.group(2)})', t)
    t = re.sub(r'(?<!!)\[([^\]]+)\]\(([^)\s]+)\)', lien, t)
    open(os.path.join(wiki, page + '.md'), 'w', encoding='utf-8', newline='\n').write(t)
    print(page)
