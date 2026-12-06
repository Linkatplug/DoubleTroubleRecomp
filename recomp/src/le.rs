//! Chargeur LE (DOS/4GW) pour le traducteur : objets en mémoire, relocations appliquées (portage de tools/le.py).
//!
//! Lit le TUCKER.EXE d'origine (jamais modifié). Les objets gardent leur adresse de base LE (code 0x10000,
//! données 0x40000), comme dans le jeu sous DOS/4GW. `fixups` liste les adresses où une adresse absolue 32 bits
//! a été écrite, avec sa cible : c'est la meilleure source pour trouver les pointeurs de code (tables de saut,
//! rappels).

use std::collections::HashMap;

/// mêmes valeurs que runtime/rt.h
const SEL_CODE: u16 = 0x170;
const SEL_DATA: u16 = 0x178;

pub struct LeObject {
    pub base: u32,
    pub vsize: u32,
    pub flags: u32,
    pub data: Vec<u8>,
}

impl LeObject {
    pub fn is_code(&self) -> bool {
        self.flags & 4 != 0
    }
    pub fn end(&self) -> u64 {
        self.base as u64 + (self.vsize as u64).max(self.data.len() as u64)
    }
}

pub struct LeImage {
    pub objects: Vec<LeObject>,
    pub entry: u32,
    pub stack: u32,
    /// adresse du champ -> cible
    pub fixups: HashMap<u32, u32>,
}

impl LeImage {
    fn obj_at(&self, addr: u32) -> Option<&LeObject> {
        self.objects.iter().find(|o| o.base <= addr && (addr as u64) < o.end())
    }

    /// `n` octets à partir de `addr`, complétés par des zéros ; None hors image
    pub fn read(&self, addr: u32, n: usize) -> Option<Vec<u8>> {
        let o = self.obj_at(addr)?;
        let i = (addr - o.base) as usize;
        let mut v: Vec<u8> = o.data.get(i..).unwrap_or(&[]).iter().take(n).copied().collect();
        v.resize(n, 0);
        Some(v)
    }

    /// le premier objet de code
    pub fn code(&self) -> &LeObject {
        self.objects.iter().find(|o| o.is_code()).expect("aucun objet de code")
    }
}

struct Bytes<'a>(&'a [u8]);

impl Bytes<'_> {
    fn u8(&self, o: usize) -> Result<u8, String> {
        self.0.get(o).copied().ok_or_else(|| format!("fichier tronqué ({o:#x})"))
    }
    fn u16(&self, o: usize) -> Result<u16, String> {
        Ok(u16::from_le_bytes([self.u8(o)?, self.u8(o + 1)?]))
    }
    fn s16(&self, o: usize) -> Result<i16, String> {
        Ok(self.u16(o)? as i16)
    }
    fn u32(&self, o: usize) -> Result<u32, String> {
        Ok(u32::from_le_bytes([self.u8(o)?, self.u8(o + 1)?, self.u8(o + 2)?, self.u8(o + 3)?]))
    }
}

pub fn load_le(path: &std::path::Path) -> Result<LeImage, String> {
    let raw_file = std::fs::read(path).map_err(|e| format!("{} : {e}", path.display()))?;
    parse_le(&raw_file)
}

pub fn parse_le(file: &[u8]) -> Result<LeImage, String> {
    let d = Bytes(file);
    let le = d.u32(0x3C)? as usize;
    if file.get(le..le + 2) != Some(b"LE") {
        return Err("pas un exécutable LE".into());
    }
    let h = |off: usize| d.u32(le + off);
    let (npages, eip_obj, eip, esp_obj, esp) = (h(0x14)?, h(0x18)?, h(0x1C)?, h(0x20)?, h(0x24)?);
    let (page_size, last_page) = (h(0x28)? as usize, h(0x2C)? as usize);
    let (obj_tab, nobj, opt) = (h(0x40)? as usize, h(0x44)? as usize, h(0x48)? as usize);
    let (fpt, frt) = (h(0x68)? as usize, h(0x6C)? as usize);
    let data_pages = h(0x80)? as usize;

    // (vsize, base, flags, index de la première page, nombre de pages)
    let mut raw = Vec::with_capacity(nobj);
    for i in 0..nobj {
        let p = le + obj_tab + i * 24;
        raw.push((d.u32(p)?, d.u32(p + 4)?, d.u32(p + 8)?, d.u32(p + 12)? as usize, d.u32(p + 16)? as usize));
    }

    let page_file_off = |n: usize| -> Result<usize, String> {
        let e = le + opt + (n - 1) * 4;
        let num = ((d.u8(e)? as usize) << 16) | ((d.u8(e + 1)? as usize) << 8) | d.u8(e + 2)? as usize;
        Ok(data_pages + (num - 1) * page_size)
    };

    let mut objects = Vec::with_capacity(nobj);
    for &(vsize, base, flags, pidx, pcnt) in &raw {
        let mut buf = vec![0u8; (vsize as usize).max(pcnt * page_size)];
        for k in 0..pcnt {
            let n = pidx + k;
            let ln = if n == npages as usize { last_page } else { page_size };
            let off = page_file_off(n)?;
            let src = file.get(off..(off + ln).min(file.len())).unwrap_or(&[]);
            buf[k * page_size..k * page_size + src.len()].copy_from_slice(src);
        }
        objects.push(LeObject { base, vsize, flags, data: buf });
    }

    let mut fixups = HashMap::new();
    for (oi, &(_, _, _, pidx, pcnt)) in raw.iter().enumerate() {
        for k in 0..pcnt {
            let n = pidx + k;
            let mut p = le + frt + d.u32(le + fpt + (n - 1) * 4)? as usize;
            let end = le + frt + d.u32(le + fpt + n * 4)? as usize;
            while p < end {
                let (srct, flg) = (d.u8(p)?, d.u8(p + 1)?);
                p += 2;
                let stype = srct & 0x0F;
                let mut cnt = 0usize;
                let mut offs: Option<Vec<i16>> = None;
                if srct & 0x20 != 0 {
                    cnt = d.u8(p)? as usize;
                    p += 1;
                } else {
                    offs = Some(vec![d.s16(p)?]);
                    p += 2;
                }
                if flg & 3 != 0 {
                    return Err(format!("relocation externe non gérée ({})", flg & 3));
                }
                let tobj = if flg & 0x40 != 0 {
                    let v = d.u16(p)? as usize;
                    p += 2;
                    v
                } else {
                    let v = d.u8(p)? as usize;
                    p += 1;
                    v
                };
                let mut toff = 0u32;
                if stype != 2 {
                    if flg & 0x10 != 0 {
                        toff = d.u32(p)?;
                        p += 4;
                    } else {
                        toff = d.u16(p)? as u32;
                        p += 2;
                    }
                }
                let offs = match offs {
                    Some(o) => o,
                    None => {
                        let o = (0..cnt).map(|j| d.s16(p + 2 * j)).collect::<Result<Vec<_>, _>>()?;
                        p += 2 * cnt;
                        o
                    }
                };
                let t = objects.get(tobj.wrapping_sub(1)).ok_or("objet cible de relocation invalide")?;
                let (target, target_code) = (t.base.wrapping_add(toff), t.is_code());
                let ob = &mut objects[oi];
                for so in offs {
                    let a = (k * page_size) as i64 + so as i64;
                    if stype == 2 {
                        // sélecteur 16 bits : modèle à plat du runtime (rt.h)
                        let sel = if target_code { SEL_CODE } else { SEL_DATA };
                        if a >= 0 && a <= ob.data.len() as i64 - 2 {
                            ob.data[a as usize..a as usize + 2].copy_from_slice(&sel.to_le_bytes());
                        }
                        continue;
                    }
                    if stype != 7 {
                        return Err(format!("relocation de type {stype} non gérée"));
                    }
                    if a >= 0 && a <= ob.data.len() as i64 - 4 {
                        ob.data[a as usize..a as usize + 4].copy_from_slice(&target.to_le_bytes());
                        fixups.insert(ob.base.wrapping_add(a as u32), target);
                    }
                }
            }
        }
    }
    let obj = |i: u32| objects.get((i as usize).wrapping_sub(1)).map(|o| o.base).ok_or("objet d'entrée invalide");
    let entry = obj(eip_obj)?.wrapping_add(eip);
    let stack = obj(esp_obj)?.wrapping_add(esp);
    Ok(LeImage { objects, entry, stack, fixups })
}
