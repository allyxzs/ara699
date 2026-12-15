#!/usr/bin/env python3
"""Gera assets/logo.svg, print.png e demo.gif do ARA 699 (planetário:
cúpula com a constelação de 99 agentes e projetor central) só com PIL."""
import math
import os
import random

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
FUNDO, CUPULA, OURO, CREME, AZUL = (11, 17, 32), (16, 24, 46), (201, 168, 106), \
    (240, 230, 200), (168, 182, 216)


def fonte(tamanho, negrito=False):
    nome = "DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf"
    caminho = f"/usr/share/fonts/truetype/dejavu/{nome}"
    return ImageFont.truetype(caminho, tamanho) if os.path.exists(caminho) \
        else ImageFont.load_default()


def estrelas(cx, cy, rx, ry):
    rng = random.Random(699)
    pontos = []
    while len(pontos) < 99:
        ang = rng.uniform(math.pi, 2 * math.pi)
        raio = math.sqrt(rng.uniform(0.04, 0.92))
        pontos.append((cx + rx * raio * math.cos(ang), cy + ry * raio * math.sin(ang)))
    return pontos


def cena(brilho=0, largura=1100, altura=760):
    img = Image.new("RGB", (largura, altura), FUNDO)
    d = ImageDraw.Draw(img)
    d.text((36, 24), "ARA 699 · Central Suprema de Automações",
           font=fonte(33, True), fill=CREME)
    d.text((36, 68), "planetário da família 6xx: 99 agentes sob a cúpula",
           font=fonte(19), fill=AZUL)
    cx, cy, rx, ry = largura // 2, altura - 130, 470, 430
    d.pieslice([cx - rx, cy - ry, cx + rx, cy + ry], 180, 360,
               fill=CUPULA, outline=OURO, width=6)
    for ang in (200, 240, 270, 300, 340):
        x = cx + rx * math.cos(math.radians(ang))
        y = cy + ry * math.sin(math.radians(ang))
        d.line([cx, cy - 60, x, y], fill=(90, 74, 44), width=2)
    for i, (x, y) in enumerate(estrelas(cx, cy, rx, ry)):
        r = 5 if (i + brilho) % 17 == 0 else 3
        cor = CREME if i % 10 < 7 else (OURO if i % 10 < 9 else (90, 106, 138))
        d.ellipse([x - r, y - r, x + r, y + r], fill=cor)
    # projetor central
    d.polygon([(cx - 42, cy), (cx + 42, cy), (cx + 20, cy - 52), (cx - 20, cy - 52)],
              fill=(42, 58, 94), outline=OURO)
    d.ellipse([cx - 20, cy - 82, cx + 20, cy - 42], fill=OURO, outline=(138, 109, 59), width=3)
    d.line([cx - rx, cy, cx + rx, cy], fill=OURO, width=5)
    d.text((cx, cy + 34), "projetor central · ara699 · 127.0.0.1:6990",
           font=fonte(17), fill=AZUL, anchor="mm")
    d.text((cx, cy + 66), "600–698 · estado das estrelas: SIMULADO",
           font=fonte(15), fill=AZUL, anchor="mm")
    return img


def main():
    assets = os.path.join(RAIZ, "assets")
    os.makedirs(assets, exist_ok=True)
    cena().save(os.path.join(assets, "print.png"))
    quadros = [cena(brilho=i) for i in range(60)]
    quadros[0].save(os.path.join(assets, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=250, loop=0)
    pontos = estrelas(120, 205, 105, 175)
    circulos = "".join(
        f'<circle cx="{x:.0f}" cy="{y:.0f}" r="2.4" fill="#f0e6c8"/>' for x, y in pontos)
    logo = f"""<svg xmlns="http://www.w3.org/2000/svg" width="240" height="240" viewBox="0 0 240 240">
<rect width="240" height="240" rx="24" fill="#0b1120"/>
<path d="M15 205 A105 175 0 0 1 225 205 Z" fill="#10182e" stroke="#c9a86a" stroke-width="5"/>
{circulos}
<polygon points="98,205 142,205 130,168 110,168" fill="#2a3a5e" stroke="#c9a86a" stroke-width="3"/>
<circle cx="120" cy="160" r="13" fill="#c9a86a" stroke="#8a6d3b" stroke-width="3"/>
</svg>
"""
    with open(os.path.join(assets, "logo.svg"), "w", encoding="utf-8") as f:
        f.write(logo)
    print("assets do ara699 gerados: logo.svg, print.png, demo.gif")


if __name__ == "__main__":
    main()
