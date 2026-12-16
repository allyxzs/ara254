#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (960x540) com PIL.

Cena: preto/verde-lima, anel da meta à esquerda e extrato à direita,
com os números reais da demo (meta R$ 1.800, 66,7% arrecadado).
No GIF, o anel enche até o percentual da demo.
"""
import math
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
L, A = 960, 540
BG, VIDRO, BORDA = (5, 8, 7), (20, 36, 15), (70, 110, 40)
TEXTO, MUTED, LIMA = (247, 254, 231), (163, 177, 138), (163, 230, 53)


def fonte(tamanho, negrito=False):
    nome = "DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf"
    for pasta in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"):
        if os.path.exists(pasta + nome):
            return ImageFont.truetype(pasta + nome, tamanho)
    return ImageFont.load_default()


def cena(fracao):
    img = Image.new("RGB", (L, A), BG)
    dr = ImageDraw.Draw(img)
    dr.ellipse([660, -240, 1160, 260], fill=(26, 46, 5))
    dr.text((36, 28), "ARA 254 · Vaquinhas Transparentes", font=fonte(30, True), fill=TEXTO)
    dr.text((36, 68), "Festa de fim de ano da turma · prazo 2026-12-20",
            font=fonte(16), fill=MUTED)
    # cartão do anel
    dr.rounded_rectangle([36, 104, 356, 504], 22, fill=VIDRO, outline=BORDA)
    cx, cy, raio = 196, 238, 96
    dr.ellipse([cx - raio, cy - raio, cx + raio, cy + raio], outline=(20, 36, 15), width=26)
    varredura = 360 * 0.667 * fracao
    dr.arc([cx - raio, cy - raio, cx + raio, cy + raio], -90, -90 + varredura,
           fill=LIMA, width=26)
    pct = f"{66.7 * fracao:.1f}%".replace(".", ",")
    dr.text((cx, cy - 24), pct, font=fonte(40, True), fill=TEXTO, anchor="ma")
    dr.text((cx, cy + 26), "da meta", font=fonte(15), fill=MUTED, anchor="ma")
    linhas = [("Meta", "R$ 1.800,00"), ("Arrecadado", "R$ 1.200,00"),
              ("Gasto", "R$ 856,50"), ("Saldo", "R$ 343,50"), ("Falta", "R$ 600,00")]
    for i, (rotulo, valor) in enumerate(linhas):
        y = 362 + i * 27
        dr.text((60, y), rotulo, font=fonte(15), fill=MUTED)
        dr.text((332, y), valor, font=fonte(16, True), fill=TEXTO, anchor="ra")
    # extrato
    dr.rounded_rectangle([372, 104, 924, 504], 22, fill=VIDRO, outline=BORDA)
    dr.text((396, 120), "Extrato", font=fonte(20, True), fill=TEXTO)
    lancamentos = [
        ("10/12", "Lia · cota cheia", "+ R$ 300,00", "R$ 300,00", True),
        ("10/12", "Rafa · cota cheia", "+ R$ 300,00", "R$ 600,00", True),
        ("11/12", "Theo · primeira metade", "+ R$ 150,00", "R$ 750,00", True),
        ("12/12", "Mia · cota cheia", "+ R$ 300,00", "R$ 1.200,00", True),
        ("13/12", "Salão do bairro · reserva", "− R$ 450,00", "R$ 750,00", False),
        ("14/12", "Mercado Central · bebidas", "− R$ 382,50", "R$ 367,50", False),
        ("14/12", "Depósito de gelo · sem comprovante", "− R$ 24,00", "R$ 343,50", False),
    ]
    for i, (quando, nome, valor, saldo, positivo) in enumerate(lancamentos):
        y = 162 + i * 42
        dr.text((396, y), quando, font=fonte(14), fill=MUTED)
        dr.text((452, y), nome[:38], font=fonte(15), fill=TEXTO)
        dr.text((796, y), valor, font=fonte(15, True),
                fill=LIMA if positivo else (252, 165, 165), anchor="ra")
        dr.text((900, y), saldo, font=fonte(14), fill=MUTED, anchor="ra")
        dr.line([(396, y + 30), (900, y + 30)], fill=(40, 60, 25))
    dr.rounded_rectangle([396, 462, 900, 492], 12, fill=(50, 30, 20), outline=(150, 90, 60))
    dr.text((410, 468), "Alerta: possível duplicidade de Theo (R$ 150,00 × 2)",
            font=fonte(14, True), fill=(254, 215, 170))
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(1.0).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(f / 11) for f in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=140, loop=0)
    print("assets/print.png e assets/demo.gif gerados")


if __name__ == "__main__":
    main()
