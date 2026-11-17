"""Sahte Steam cevaplarıyla test (ağa çıkmaz): python tests/test_steam_dil.py"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import steam_dil as s  # noqa: E402


def c(i, dil, ok=True):
    return {str(i): {"success": ok, "data": {"supported_languages": dil}} if ok else {"success": False}}


TR_SES = "English<strong>*</strong>, Turkish<strong>*</strong>, French<br><strong>*</strong>languages with full audio support"
TR_ARAYUZ = "English<strong>*</strong>, Turkish, French<br><strong>*</strong>languages with full audio support"
YOK = "English<strong>*</strong>, French"

assert s.ayristir(c(1, TR_SES), 1) == {"turkce": True, "arayuz": True, "ses": True}
assert s.ayristir(c(1, TR_ARAYUZ), 1) == {"turkce": True, "arayuz": True, "ses": False}
assert s.ayristir(c(1, YOK), 1)["turkce"] is False
assert s.ayristir(c(1, "", ok=False), 1) is None

cagri = []
def sahte(i):
    cagri.append(i)
    return c(i, TR_ARAYUZ if i == 2 else YOK)

ob = {}
oy = [{"ad": "A", "steam_appid": 1}, {"ad": "B", "steam_appid": 2}, {"ad": "C"}]
r = s.tara(oy, ob, sahte, bekle=0)
assert len(r) == 2 and cagri == [1, 2]
s.tara(oy, ob, sahte, bekle=0)
assert cagri == [1, 2], "önbellek kullanılmalı"
assert s.rapor(r) == 1 and s.rapor([r[0]]) == 0
print("tamam")
