use crate::urlscanner::types::*;

        #[derive(Clone, Debug)]
    pub enum UrlscannerCreateScanBodyCountry {
        #[serde(rename = "AF")]
        Af,
        #[serde(rename = "AL")]
        Al,
        #[serde(rename = "DZ")]
        Dz,
        #[serde(rename = "AD")]
        Ad,
        #[serde(rename = "AO")]
        Ao,
        #[serde(rename = "AG")]
        Ag,
        #[serde(rename = "AR")]
        Ar,
        #[serde(rename = "AM")]
        Am,
        #[serde(rename = "AU")]
        Au,
        #[serde(rename = "AT")]
        At,
        #[serde(rename = "AZ")]
        Az,
        #[serde(rename = "BH")]
        Bh,
        #[serde(rename = "BD")]
        Bd,
        #[serde(rename = "BB")]
        Bb,
        #[serde(rename = "BY")]
        By,
        #[serde(rename = "BE")]
        Be,
        #[serde(rename = "BZ")]
        Bz,
        #[serde(rename = "BJ")]
        Bj,
        #[serde(rename = "BM")]
        Bm,
        #[serde(rename = "BT")]
        Bt,
        #[serde(rename = "BO")]
        Bo,
        #[serde(rename = "BA")]
        Ba,
        #[serde(rename = "BW")]
        Bw,
        #[serde(rename = "BR")]
        Br,
        #[serde(rename = "BN")]
        Bn,
        #[serde(rename = "BG")]
        Bg,
        #[serde(rename = "BF")]
        Bf,
        #[serde(rename = "BI")]
        Bi,
        #[serde(rename = "KH")]
        Kh,
        #[serde(rename = "CM")]
        Cm,
        #[serde(rename = "CA")]
        Ca,
        #[serde(rename = "CV")]
        Cv,
        #[serde(rename = "KY")]
        Ky,
        #[serde(rename = "CF")]
        Cf,
        #[serde(rename = "TD")]
        Td,
        #[serde(rename = "CL")]
        Cl,
        #[serde(rename = "CN")]
        Cn,
        #[serde(rename = "CO")]
        Co,
        #[serde(rename = "KM")]
        Km,
        #[serde(rename = "CG")]
        Cg,
        #[serde(rename = "CR")]
        Cr,
        #[serde(rename = "CI")]
        Ci,
        #[serde(rename = "HR")]
        Hr,
        #[serde(rename = "CU")]
        Cu,
        #[serde(rename = "CY")]
        Cy,
        #[serde(rename = "CZ")]
        Cz,
        #[serde(rename = "CD")]
        Cd,
        #[serde(rename = "DK")]
        Dk,
        #[serde(rename = "DJ")]
        Dj,
        #[serde(rename = "DM")]
        Dm,
        #[serde(rename = "DO")]
        Do,
        #[serde(rename = "EC")]
        Ec,
        #[serde(rename = "EG")]
        Eg,
        #[serde(rename = "SV")]
        Sv,
        #[serde(rename = "GQ")]
        Gq,
        #[serde(rename = "ER")]
        Er,
        #[serde(rename = "EE")]
        Ee,
        #[serde(rename = "SZ")]
        Sz,
        #[serde(rename = "ET")]
        Et,
        #[serde(rename = "FJ")]
        Fj,
        #[serde(rename = "FI")]
        Fi,
        #[serde(rename = "FR")]
        Fr,
        #[serde(rename = "GA")]
        Ga,
        #[serde(rename = "GE")]
        Ge,
        #[serde(rename = "DE")]
        De,
        #[serde(rename = "GH")]
        Gh,
        #[serde(rename = "GR")]
        Gr,
        #[serde(rename = "GL")]
        Gl,
        #[serde(rename = "GD")]
        Gd,
        #[serde(rename = "GT")]
        Gt,
        #[serde(rename = "GN")]
        Gn,
        #[serde(rename = "GW")]
        Gw,
        #[serde(rename = "GY")]
        Gy,
        #[serde(rename = "HT")]
        Ht,
        #[serde(rename = "HN")]
        Hn,
        #[serde(rename = "HU")]
        Hu,
        #[serde(rename = "IS")]
        Is,
        #[serde(rename = "ID")]
        Id,
        #[serde(rename = "IR")]
        Ir,
        #[serde(rename = "IQ")]
        Iq,
        #[serde(rename = "IE")]
        Ie,
        #[serde(rename = "IL")]
        Il,
        #[serde(rename = "IT")]
        It,
        #[serde(rename = "JM")]
        Jm,
        #[serde(rename = "JP")]
        Jp,
        #[serde(rename = "JO")]
        Jo,
        #[serde(rename = "KZ")]
        Kz,
        #[serde(rename = "KE")]
        Ke,
        #[serde(rename = "KI")]
        Ki,
        #[serde(rename = "KW")]
        Kw,
        #[serde(rename = "KG")]
        Kg,
        #[serde(rename = "LA")]
        La,
        #[serde(rename = "LV")]
        Lv,
        #[serde(rename = "LB")]
        Lb,
        #[serde(rename = "LS")]
        Ls,
        #[serde(rename = "LR")]
        Lr,
        #[serde(rename = "LY")]
        Ly,
        #[serde(rename = "LI")]
        Li,
        #[serde(rename = "LT")]
        Lt,
        #[serde(rename = "LU")]
        Lu,
        #[serde(rename = "MO")]
        Mo,
        #[serde(rename = "MG")]
        Mg,
        #[serde(rename = "MW")]
        Mw,
        #[serde(rename = "MY")]
        My,
        #[serde(rename = "MV")]
        Mv,
        #[serde(rename = "ML")]
        Ml,
        #[serde(rename = "MR")]
        Mr,
        #[serde(rename = "MU")]
        Mu,
        #[serde(rename = "MX")]
        Mx,
        #[serde(rename = "FM")]
        Fm,
        #[serde(rename = "MD")]
        Md,
        #[serde(rename = "MC")]
        Mc,
        #[serde(rename = "MN")]
        Mn,
        #[serde(rename = "MS")]
        Ms,
        #[serde(rename = "MA")]
        Ma,
        #[serde(rename = "MZ")]
        Mz,
        #[serde(rename = "MM")]
        Mm,
        #[serde(rename = "NA")]
        Na,
        #[serde(rename = "NR")]
        Nr,
        #[serde(rename = "NP")]
        Np,
        #[serde(rename = "NL")]
        Nl,
        #[serde(rename = "NZ")]
        Nz,
        #[serde(rename = "NI")]
        Ni,
        #[serde(rename = "NE")]
        Ne,
        #[serde(rename = "NG")]
        Ng,
        #[serde(rename = "KP")]
        Kp,
        #[serde(rename = "MK")]
        Mk,
        #[serde(rename = "NO")]
        No,
        #[serde(rename = "OM")]
        Om,
        #[serde(rename = "PK")]
        Pk,
        #[serde(rename = "PS")]
        Ps,
        #[serde(rename = "PA")]
        Pa,
        #[serde(rename = "PG")]
        Pg,
        #[serde(rename = "PY")]
        Py,
        #[serde(rename = "PE")]
        Pe,
        #[serde(rename = "PH")]
        Ph,
        #[serde(rename = "PL")]
        Pl,
        #[serde(rename = "PT")]
        Pt,
        #[serde(rename = "QA")]
        Qa,
        #[serde(rename = "RO")]
        Ro,
        #[serde(rename = "RU")]
        Ru,
        #[serde(rename = "RW")]
        Rw,
        #[serde(rename = "SH")]
        Sh,
        #[serde(rename = "KN")]
        Kn,
        #[serde(rename = "LC")]
        Lc,
        #[serde(rename = "VC")]
        Vc,
        #[serde(rename = "WS")]
        Ws,
        #[serde(rename = "SM")]
        Sm,
        #[serde(rename = "ST")]
        St,
        #[serde(rename = "SA")]
        Sa,
        #[serde(rename = "SN")]
        Sn,
        #[serde(rename = "RS")]
        Rs,
        #[serde(rename = "SC")]
        Sc,
        #[serde(rename = "SL")]
        Sl,
        #[serde(rename = "SK")]
        Sk,
        #[serde(rename = "SI")]
        Si,
        #[serde(rename = "SB")]
        Sb,
        #[serde(rename = "SO")]
        So,
        #[serde(rename = "ZA")]
        Za,
        #[serde(rename = "KR")]
        Kr,
        #[serde(rename = "SS")]
        Ss,
        #[serde(rename = "ES")]
        Es,
        #[serde(rename = "LK")]
        Lk,
        #[serde(rename = "SD")]
        Sd,
        #[serde(rename = "SR")]
        Sr,
        #[serde(rename = "SE")]
        Se,
        #[serde(rename = "CH")]
        Ch,
        #[serde(rename = "SY")]
        Sy,
        #[serde(rename = "TW")]
        Tw,
        #[serde(rename = "TJ")]
        Tj,
        #[serde(rename = "TZ")]
        Tz,
        #[serde(rename = "TH")]
        Th,
        #[serde(rename = "BS")]
        Bs,
        #[serde(rename = "GM")]
        Gm,
        #[serde(rename = "TL")]
        Tl,
        #[serde(rename = "TG")]
        Tg,
        #[serde(rename = "TO")]
        To,
        #[serde(rename = "TT")]
        Tt,
        #[serde(rename = "TN")]
        Tn,
        #[serde(rename = "TR")]
        Tr,
        #[serde(rename = "TM")]
        Tm,
        #[serde(rename = "UG")]
        Ug,
        #[serde(rename = "UA")]
        Ua,
        #[serde(rename = "AE")]
        Ae,
        #[serde(rename = "GB")]
        Gb,
        #[serde(rename = "US")]
        Us,
        #[serde(rename = "UY")]
        Uy,
        #[serde(rename = "UZ")]
        Uz,
        #[serde(rename = "VU")]
        Vu,
        #[serde(rename = "VE")]
        Ve,
        #[serde(rename = "VN")]
        Vn,
        #[serde(rename = "YE")]
        Ye,
        #[serde(rename = "ZM")]
        Zm,
        #[serde(rename = "ZW")]
        Zw,
    }

    impl ::std::fmt::Display for UrlscannerCreateScanBodyCountry {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Af => f.write_str("AF"),
                Self::Al => f.write_str("AL"),
                Self::Dz => f.write_str("DZ"),
                Self::Ad => f.write_str("AD"),
                Self::Ao => f.write_str("AO"),
                Self::Ag => f.write_str("AG"),
                Self::Ar => f.write_str("AR"),
                Self::Am => f.write_str("AM"),
                Self::Au => f.write_str("AU"),
                Self::At => f.write_str("AT"),
                Self::Az => f.write_str("AZ"),
                Self::Bh => f.write_str("BH"),
                Self::Bd => f.write_str("BD"),
                Self::Bb => f.write_str("BB"),
                Self::By => f.write_str("BY"),
                Self::Be => f.write_str("BE"),
                Self::Bz => f.write_str("BZ"),
                Self::Bj => f.write_str("BJ"),
                Self::Bm => f.write_str("BM"),
                Self::Bt => f.write_str("BT"),
                Self::Bo => f.write_str("BO"),
                Self::Ba => f.write_str("BA"),
                Self::Bw => f.write_str("BW"),
                Self::Br => f.write_str("BR"),
                Self::Bn => f.write_str("BN"),
                Self::Bg => f.write_str("BG"),
                Self::Bf => f.write_str("BF"),
                Self::Bi => f.write_str("BI"),
                Self::Kh => f.write_str("KH"),
                Self::Cm => f.write_str("CM"),
                Self::Ca => f.write_str("CA"),
                Self::Cv => f.write_str("CV"),
                Self::Ky => f.write_str("KY"),
                Self::Cf => f.write_str("CF"),
                Self::Td => f.write_str("TD"),
                Self::Cl => f.write_str("CL"),
                Self::Cn => f.write_str("CN"),
                Self::Co => f.write_str("CO"),
                Self::Km => f.write_str("KM"),
                Self::Cg => f.write_str("CG"),
                Self::Cr => f.write_str("CR"),
                Self::Ci => f.write_str("CI"),
                Self::Hr => f.write_str("HR"),
                Self::Cu => f.write_str("CU"),
                Self::Cy => f.write_str("CY"),
                Self::Cz => f.write_str("CZ"),
                Self::Cd => f.write_str("CD"),
                Self::Dk => f.write_str("DK"),
                Self::Dj => f.write_str("DJ"),
                Self::Dm => f.write_str("DM"),
                Self::Do => f.write_str("DO"),
                Self::Ec => f.write_str("EC"),
                Self::Eg => f.write_str("EG"),
                Self::Sv => f.write_str("SV"),
                Self::Gq => f.write_str("GQ"),
                Self::Er => f.write_str("ER"),
                Self::Ee => f.write_str("EE"),
                Self::Sz => f.write_str("SZ"),
                Self::Et => f.write_str("ET"),
                Self::Fj => f.write_str("FJ"),
                Self::Fi => f.write_str("FI"),
                Self::Fr => f.write_str("FR"),
                Self::Ga => f.write_str("GA"),
                Self::Ge => f.write_str("GE"),
                Self::De => f.write_str("DE"),
                Self::Gh => f.write_str("GH"),
                Self::Gr => f.write_str("GR"),
                Self::Gl => f.write_str("GL"),
                Self::Gd => f.write_str("GD"),
                Self::Gt => f.write_str("GT"),
                Self::Gn => f.write_str("GN"),
                Self::Gw => f.write_str("GW"),
                Self::Gy => f.write_str("GY"),
                Self::Ht => f.write_str("HT"),
                Self::Hn => f.write_str("HN"),
                Self::Hu => f.write_str("HU"),
                Self::Is => f.write_str("IS"),
                Self::Id => f.write_str("ID"),
                Self::Ir => f.write_str("IR"),
                Self::Iq => f.write_str("IQ"),
                Self::Ie => f.write_str("IE"),
                Self::Il => f.write_str("IL"),
                Self::It => f.write_str("IT"),
                Self::Jm => f.write_str("JM"),
                Self::Jp => f.write_str("JP"),
                Self::Jo => f.write_str("JO"),
                Self::Kz => f.write_str("KZ"),
                Self::Ke => f.write_str("KE"),
                Self::Ki => f.write_str("KI"),
                Self::Kw => f.write_str("KW"),
                Self::Kg => f.write_str("KG"),
                Self::La => f.write_str("LA"),
                Self::Lv => f.write_str("LV"),
                Self::Lb => f.write_str("LB"),
                Self::Ls => f.write_str("LS"),
                Self::Lr => f.write_str("LR"),
                Self::Ly => f.write_str("LY"),
                Self::Li => f.write_str("LI"),
                Self::Lt => f.write_str("LT"),
                Self::Lu => f.write_str("LU"),
                Self::Mo => f.write_str("MO"),
                Self::Mg => f.write_str("MG"),
                Self::Mw => f.write_str("MW"),
                Self::My => f.write_str("MY"),
                Self::Mv => f.write_str("MV"),
                Self::Ml => f.write_str("ML"),
                Self::Mr => f.write_str("MR"),
                Self::Mu => f.write_str("MU"),
                Self::Mx => f.write_str("MX"),
                Self::Fm => f.write_str("FM"),
                Self::Md => f.write_str("MD"),
                Self::Mc => f.write_str("MC"),
                Self::Mn => f.write_str("MN"),
                Self::Ms => f.write_str("MS"),
                Self::Ma => f.write_str("MA"),
                Self::Mz => f.write_str("MZ"),
                Self::Mm => f.write_str("MM"),
                Self::Na => f.write_str("NA"),
                Self::Nr => f.write_str("NR"),
                Self::Np => f.write_str("NP"),
                Self::Nl => f.write_str("NL"),
                Self::Nz => f.write_str("NZ"),
                Self::Ni => f.write_str("NI"),
                Self::Ne => f.write_str("NE"),
                Self::Ng => f.write_str("NG"),
                Self::Kp => f.write_str("KP"),
                Self::Mk => f.write_str("MK"),
                Self::No => f.write_str("NO"),
                Self::Om => f.write_str("OM"),
                Self::Pk => f.write_str("PK"),
                Self::Ps => f.write_str("PS"),
                Self::Pa => f.write_str("PA"),
                Self::Pg => f.write_str("PG"),
                Self::Py => f.write_str("PY"),
                Self::Pe => f.write_str("PE"),
                Self::Ph => f.write_str("PH"),
                Self::Pl => f.write_str("PL"),
                Self::Pt => f.write_str("PT"),
                Self::Qa => f.write_str("QA"),
                Self::Ro => f.write_str("RO"),
                Self::Ru => f.write_str("RU"),
                Self::Rw => f.write_str("RW"),
                Self::Sh => f.write_str("SH"),
                Self::Kn => f.write_str("KN"),
                Self::Lc => f.write_str("LC"),
                Self::Vc => f.write_str("VC"),
                Self::Ws => f.write_str("WS"),
                Self::Sm => f.write_str("SM"),
                Self::St => f.write_str("ST"),
                Self::Sa => f.write_str("SA"),
                Self::Sn => f.write_str("SN"),
                Self::Rs => f.write_str("RS"),
                Self::Sc => f.write_str("SC"),
                Self::Sl => f.write_str("SL"),
                Self::Sk => f.write_str("SK"),
                Self::Si => f.write_str("SI"),
                Self::Sb => f.write_str("SB"),
                Self::So => f.write_str("SO"),
                Self::Za => f.write_str("ZA"),
                Self::Kr => f.write_str("KR"),
                Self::Ss => f.write_str("SS"),
                Self::Es => f.write_str("ES"),
                Self::Lk => f.write_str("LK"),
                Self::Sd => f.write_str("SD"),
                Self::Sr => f.write_str("SR"),
                Self::Se => f.write_str("SE"),
                Self::Ch => f.write_str("CH"),
                Self::Sy => f.write_str("SY"),
                Self::Tw => f.write_str("TW"),
                Self::Tj => f.write_str("TJ"),
                Self::Tz => f.write_str("TZ"),
                Self::Th => f.write_str("TH"),
                Self::Bs => f.write_str("BS"),
                Self::Gm => f.write_str("GM"),
                Self::Tl => f.write_str("TL"),
                Self::Tg => f.write_str("TG"),
                Self::To => f.write_str("TO"),
                Self::Tt => f.write_str("TT"),
                Self::Tn => f.write_str("TN"),
                Self::Tr => f.write_str("TR"),
                Self::Tm => f.write_str("TM"),
                Self::Ug => f.write_str("UG"),
                Self::Ua => f.write_str("UA"),
                Self::Ae => f.write_str("AE"),
                Self::Gb => f.write_str("GB"),
                Self::Us => f.write_str("US"),
                Self::Uy => f.write_str("UY"),
                Self::Uz => f.write_str("UZ"),
                Self::Vu => f.write_str("VU"),
                Self::Ve => f.write_str("VE"),
                Self::Vn => f.write_str("VN"),
                Self::Ye => f.write_str("YE"),
                Self::Zm => f.write_str("ZM"),
                Self::Zw => f.write_str("ZW"),
            }
        }
    }

    impl ::std::str::FromStr for UrlscannerCreateScanBodyCountry {
        type Err = crate::urlscanner::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::urlscanner::types::error::ConversionError> {
            match value {
                "AF" => Ok(Self::Af),
                "AL" => Ok(Self::Al),
                "DZ" => Ok(Self::Dz),
                "AD" => Ok(Self::Ad),
                "AO" => Ok(Self::Ao),
                "AG" => Ok(Self::Ag),
                "AR" => Ok(Self::Ar),
                "AM" => Ok(Self::Am),
                "AU" => Ok(Self::Au),
                "AT" => Ok(Self::At),
                "AZ" => Ok(Self::Az),
                "BH" => Ok(Self::Bh),
                "BD" => Ok(Self::Bd),
                "BB" => Ok(Self::Bb),
                "BY" => Ok(Self::By),
                "BE" => Ok(Self::Be),
                "BZ" => Ok(Self::Bz),
                "BJ" => Ok(Self::Bj),
                "BM" => Ok(Self::Bm),
                "BT" => Ok(Self::Bt),
                "BO" => Ok(Self::Bo),
                "BA" => Ok(Self::Ba),
                "BW" => Ok(Self::Bw),
                "BR" => Ok(Self::Br),
                "BN" => Ok(Self::Bn),
                "BG" => Ok(Self::Bg),
                "BF" => Ok(Self::Bf),
                "BI" => Ok(Self::Bi),
                "KH" => Ok(Self::Kh),
                "CM" => Ok(Self::Cm),
                "CA" => Ok(Self::Ca),
                "CV" => Ok(Self::Cv),
                "KY" => Ok(Self::Ky),
                "CF" => Ok(Self::Cf),
                "TD" => Ok(Self::Td),
                "CL" => Ok(Self::Cl),
                "CN" => Ok(Self::Cn),
                "CO" => Ok(Self::Co),
                "KM" => Ok(Self::Km),
                "CG" => Ok(Self::Cg),
                "CR" => Ok(Self::Cr),
                "CI" => Ok(Self::Ci),
                "HR" => Ok(Self::Hr),
                "CU" => Ok(Self::Cu),
                "CY" => Ok(Self::Cy),
                "CZ" => Ok(Self::Cz),
                "CD" => Ok(Self::Cd),
                "DK" => Ok(Self::Dk),
                "DJ" => Ok(Self::Dj),
                "DM" => Ok(Self::Dm),
                "DO" => Ok(Self::Do),
                "EC" => Ok(Self::Ec),
                "EG" => Ok(Self::Eg),
                "SV" => Ok(Self::Sv),
                "GQ" => Ok(Self::Gq),
                "ER" => Ok(Self::Er),
                "EE" => Ok(Self::Ee),
                "SZ" => Ok(Self::Sz),
                "ET" => Ok(Self::Et),
                "FJ" => Ok(Self::Fj),
                "FI" => Ok(Self::Fi),
                "FR" => Ok(Self::Fr),
                "GA" => Ok(Self::Ga),
                "GE" => Ok(Self::Ge),
                "DE" => Ok(Self::De),
                "GH" => Ok(Self::Gh),
                "GR" => Ok(Self::Gr),
                "GL" => Ok(Self::Gl),
                "GD" => Ok(Self::Gd),
                "GT" => Ok(Self::Gt),
                "GN" => Ok(Self::Gn),
                "GW" => Ok(Self::Gw),
                "GY" => Ok(Self::Gy),
                "HT" => Ok(Self::Ht),
                "HN" => Ok(Self::Hn),
                "HU" => Ok(Self::Hu),
                "IS" => Ok(Self::Is),
                "ID" => Ok(Self::Id),
                "IR" => Ok(Self::Ir),
                "IQ" => Ok(Self::Iq),
                "IE" => Ok(Self::Ie),
                "IL" => Ok(Self::Il),
                "IT" => Ok(Self::It),
                "JM" => Ok(Self::Jm),
                "JP" => Ok(Self::Jp),
                "JO" => Ok(Self::Jo),
                "KZ" => Ok(Self::Kz),
                "KE" => Ok(Self::Ke),
                "KI" => Ok(Self::Ki),
                "KW" => Ok(Self::Kw),
                "KG" => Ok(Self::Kg),
                "LA" => Ok(Self::La),
                "LV" => Ok(Self::Lv),
                "LB" => Ok(Self::Lb),
                "LS" => Ok(Self::Ls),
                "LR" => Ok(Self::Lr),
                "LY" => Ok(Self::Ly),
                "LI" => Ok(Self::Li),
                "LT" => Ok(Self::Lt),
                "LU" => Ok(Self::Lu),
                "MO" => Ok(Self::Mo),
                "MG" => Ok(Self::Mg),
                "MW" => Ok(Self::Mw),
                "MY" => Ok(Self::My),
                "MV" => Ok(Self::Mv),
                "ML" => Ok(Self::Ml),
                "MR" => Ok(Self::Mr),
                "MU" => Ok(Self::Mu),
                "MX" => Ok(Self::Mx),
                "FM" => Ok(Self::Fm),
                "MD" => Ok(Self::Md),
                "MC" => Ok(Self::Mc),
                "MN" => Ok(Self::Mn),
                "MS" => Ok(Self::Ms),
                "MA" => Ok(Self::Ma),
                "MZ" => Ok(Self::Mz),
                "MM" => Ok(Self::Mm),
                "NA" => Ok(Self::Na),
                "NR" => Ok(Self::Nr),
                "NP" => Ok(Self::Np),
                "NL" => Ok(Self::Nl),
                "NZ" => Ok(Self::Nz),
                "NI" => Ok(Self::Ni),
                "NE" => Ok(Self::Ne),
                "NG" => Ok(Self::Ng),
                "KP" => Ok(Self::Kp),
                "MK" => Ok(Self::Mk),
                "NO" => Ok(Self::No),
                "OM" => Ok(Self::Om),
                "PK" => Ok(Self::Pk),
                "PS" => Ok(Self::Ps),
                "PA" => Ok(Self::Pa),
                "PG" => Ok(Self::Pg),
                "PY" => Ok(Self::Py),
                "PE" => Ok(Self::Pe),
                "PH" => Ok(Self::Ph),
                "PL" => Ok(Self::Pl),
                "PT" => Ok(Self::Pt),
                "QA" => Ok(Self::Qa),
                "RO" => Ok(Self::Ro),
                "RU" => Ok(Self::Ru),
                "RW" => Ok(Self::Rw),
                "SH" => Ok(Self::Sh),
                "KN" => Ok(Self::Kn),
                "LC" => Ok(Self::Lc),
                "VC" => Ok(Self::Vc),
                "WS" => Ok(Self::Ws),
                "SM" => Ok(Self::Sm),
                "ST" => Ok(Self::St),
                "SA" => Ok(Self::Sa),
                "SN" => Ok(Self::Sn),
                "RS" => Ok(Self::Rs),
                "SC" => Ok(Self::Sc),
                "SL" => Ok(Self::Sl),
                "SK" => Ok(Self::Sk),
                "SI" => Ok(Self::Si),
                "SB" => Ok(Self::Sb),
                "SO" => Ok(Self::So),
                "ZA" => Ok(Self::Za),
                "KR" => Ok(Self::Kr),
                "SS" => Ok(Self::Ss),
                "ES" => Ok(Self::Es),
                "LK" => Ok(Self::Lk),
                "SD" => Ok(Self::Sd),
                "SR" => Ok(Self::Sr),
                "SE" => Ok(Self::Se),
                "CH" => Ok(Self::Ch),
                "SY" => Ok(Self::Sy),
                "TW" => Ok(Self::Tw),
                "TJ" => Ok(Self::Tj),
                "TZ" => Ok(Self::Tz),
                "TH" => Ok(Self::Th),
                "BS" => Ok(Self::Bs),
                "GM" => Ok(Self::Gm),
                "TL" => Ok(Self::Tl),
                "TG" => Ok(Self::Tg),
                "TO" => Ok(Self::To),
                "TT" => Ok(Self::Tt),
                "TN" => Ok(Self::Tn),
                "TR" => Ok(Self::Tr),
                "TM" => Ok(Self::Tm),
                "UG" => Ok(Self::Ug),
                "UA" => Ok(Self::Ua),
                "AE" => Ok(Self::Ae),
                "GB" => Ok(Self::Gb),
                "US" => Ok(Self::Us),
                "UY" => Ok(Self::Uy),
                "UZ" => Ok(Self::Uz),
                "VU" => Ok(Self::Vu),
                "VE" => Ok(Self::Ve),
                "VN" => Ok(Self::Vn),
                "YE" => Ok(Self::Ye),
                "ZM" => Ok(Self::Zm),
                "ZW" => Ok(Self::Zw),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for UrlscannerCreateScanBodyCountry {
        type Error = crate::urlscanner::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::urlscanner::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for UrlscannerCreateScanBodyCountry {
        type Error = crate::urlscanner::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::urlscanner::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for UrlscannerCreateScanBodyCountry {
        type Error = crate::urlscanner::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::urlscanner::types::error::ConversionError> {
            value.parse()
        }
    }

        #[derive(Clone, Debug)]
        pub struct UrlscannerCreateScanBulkV2BodyItem {
            custom_headers: ::std::result::Result<
                ::std::collections::HashMap<::std::string::String, ::std::string::String>,
                ::std::string::String,
            >,
            customagent: ::std::result::Result<
                ::std::option::Option<super::UrlscannerCreateScanBulkV2BodyItemCustomagent>,
                ::std::string::String,
            >,
            referer: ::std::result::Result<
                ::std::option::Option<super::UrlscannerCreateScanBulkV2BodyItemReferer>,
                ::std::string::String,
            >,
            screenshots_resolutions: ::std::result::Result<
                ::std::vec::Vec<
                    super::UrlscannerCreateScanBulkV2BodyItemScreenshotsResolutionsItem,
                >,
                ::std::string::String,
            >,
            url: ::std::result::Result<::std::string::String, ::std::string::String>,
            visibility: ::std::result::Result<
                ::std::option::Option<super::UrlscannerCreateScanBulkV2BodyItemVisibility>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for UrlscannerCreateScanBulkV2BodyItem {
            fn default() -> Self {
                Self {
                    custom_headers: Ok(Default::default()),
                    customagent: Ok(Default::default()),
                    referer: Ok(Default::default()),
                    screenshots_resolutions: Ok(Default::default()),
                    url: Err("no value supplied for url".to_string()),
                    visibility: Ok(Default::default()),
                }
            }
        }

        impl UrlscannerCreateScanBulkV2BodyItem {
            pub fn custom_headers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<::std::string::String, ::std::string::String>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.custom_headers = value.try_into().map_err(|e| {
                    format!("error converting supplied value for custom_headers: {e}")
                });
                self
            }
            pub fn customagent<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::UrlscannerCreateScanBulkV2BodyItemCustomagent>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.customagent = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for customagent: {e}"));
                self
            }
            pub fn referer<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::UrlscannerCreateScanBulkV2BodyItemReferer>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.referer = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for referer: {e}"));
                self
            }
            pub fn screenshots_resolutions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<
                        super::UrlscannerCreateScanBulkV2BodyItemScreenshotsResolutionsItem,
                    >,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.screenshots_resolutions = value.try_into().map_err(|e| {
                    format!("error converting supplied value for screenshots_resolutions: {e}")
                });
                self
            }
            pub fn url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.url = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for url: {e}"));
                self
            }
            pub fn visibility<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::UrlscannerCreateScanBulkV2BodyItemVisibility>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.visibility = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for visibility: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<UrlscannerCreateScanBulkV2BodyItem>
            for super::UrlscannerCreateScanBulkV2BodyItem
        {
            type Error = super::error::ConversionError;
            fn try_from(
                value: UrlscannerCreateScanBulkV2BodyItem,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    custom_headers: value.custom_headers?,
                    customagent: value.customagent?,
                    referer: value.referer?,
                    screenshots_resolutions: value.screenshots_resolutions?,
                    url: value.url?,
                    visibility: value.visibility?,
                })
            }
        }

        impl ::std::convert::From<super::UrlscannerCreateScanBulkV2BodyItem>
            for UrlscannerCreateScanBulkV2BodyItem
        {
            fn from(value: super::UrlscannerCreateScanBulkV2BodyItem) -> Self {
                Self {
                    custom_headers: Ok(value.custom_headers),
                    customagent: Ok(value.customagent),
                    referer: Ok(value.referer),
                    screenshots_resolutions: Ok(value.screenshots_resolutions),
                    url: Ok(value.url),
                    visibility: Ok(value.visibility),
                }
            }
        }

    ///`UrlscannerCreateScanBulkV2BodyItemCustomagent`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 4096
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct UrlscannerCreateScanBulkV2BodyItemCustomagent(::std::string::String);

    impl ::std::ops::Deref for UrlscannerCreateScanBulkV2BodyItemCustomagent {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<UrlscannerCreateScanBulkV2BodyItemCustomagent> for ::std::string::String {
        fn from(value: UrlscannerCreateScanBulkV2BodyItemCustomagent) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for UrlscannerCreateScanBulkV2BodyItemCustomagent {
        type Err = crate::urlscanner::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::urlscanner::types::error::ConversionError> {
            if value.chars().count() > 4096usize {
                return Err("longer than 4096 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for UrlscannerCreateScanBulkV2BodyItemCustomagent {
        type Error = crate::urlscanner::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::urlscanner::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for UrlscannerCreateScanBulkV2BodyItemCustomagent {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::urlscanner::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`UrlscannerCreateScanBulkV2BodyItemReferer`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 4096
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct UrlscannerCreateScanBulkV2BodyItemReferer(::std::string::String);

    impl ::std::ops::Deref for UrlscannerCreateScanBulkV2BodyItemReferer {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<UrlscannerCreateScanBulkV2BodyItemReferer> for ::std::string::String {
        fn from(value: UrlscannerCreateScanBulkV2BodyItemReferer) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for UrlscannerCreateScanBulkV2BodyItemReferer {
        type Err = crate::urlscanner::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::urlscanner::types::error::ConversionError> {
            if value.chars().count() > 4096usize {
                return Err("longer than 4096 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for UrlscannerCreateScanBulkV2BodyItemReferer {
        type Error = crate::urlscanner::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::urlscanner::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for UrlscannerCreateScanBulkV2BodyItemReferer {
        type Error = crate::urlscanner::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::urlscanner::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for UrlscannerCreateScanBulkV2BodyItemReferer {
        type Error = crate::urlscanner::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::urlscanner::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for UrlscannerCreateScanBulkV2BodyItemReferer {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::urlscanner::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

        #[derive(Clone, Debug)]
        pub struct UrlscannerCreateScanV2Body {
            country: ::std::result::Result<
                ::std::option::Option<super::UrlscannerCreateScanV2BodyCountry>,
                ::std::string::String,
            >,
            custom_headers: ::std::result::Result<
                ::std::collections::HashMap<::std::string::String, ::std::string::String>,
                ::std::string::String,
            >,
            customagent: ::std::result::Result<
                ::std::option::Option<super::UrlscannerCreateScanV2BodyCustomagent>,
                ::std::string::String,
            >,
            referer: ::std::result::Result<
                ::std::option::Option<super::UrlscannerCreateScanV2BodyReferer>,
                ::std::string::String,
            >,
            screenshots_resolutions: ::std::result::Result<
                ::std::vec::Vec<super::UrlscannerCreateScanV2BodyScreenshotsResolutionsItem>,
                ::std::string::String,
            >,
            url: ::std::result::Result<::std::string::String, ::std::string::String>,
            visibility: ::std::result::Result<
                ::std::option::Option<super::UrlscannerCreateScanV2BodyVisibility>,
                ::std::string::String,
            >,
        }

        impl ::std::default::Default for UrlscannerCreateScanV2Body {
            fn default() -> Self {
                Self {
                    country: Ok(Default::default()),
                    custom_headers: Ok(Default::default()),
                    customagent: Ok(Default::default()),
                    referer: Ok(Default::default()),
                    screenshots_resolutions: Ok(Default::default()),
                    url: Err("no value supplied for url".to_string()),
                    visibility: Ok(Default::default()),
                }
            }
        }

        impl UrlscannerCreateScanV2Body {
            pub fn country<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::UrlscannerCreateScanV2BodyCountry>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.country = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for country: {e}"));
                self
            }
            pub fn custom_headers<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::collections::HashMap<::std::string::String, ::std::string::String>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.custom_headers = value.try_into().map_err(|e| {
                    format!("error converting supplied value for custom_headers: {e}")
                });
                self
            }
            pub fn customagent<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::UrlscannerCreateScanV2BodyCustomagent>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.customagent = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for customagent: {e}"));
                self
            }
            pub fn referer<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::UrlscannerCreateScanV2BodyReferer>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.referer = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for referer: {e}"));
                self
            }
            pub fn screenshots_resolutions<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::vec::Vec<super::UrlscannerCreateScanV2BodyScreenshotsResolutionsItem>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.screenshots_resolutions = value.try_into().map_err(|e| {
                    format!("error converting supplied value for screenshots_resolutions: {e}")
                });
                self
            }
            pub fn url<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<::std::string::String>,
                T::Error: ::std::fmt::Display,
            {
                self.url = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for url: {e}"));
                self
            }
            pub fn visibility<T>(mut self, value: T) -> Self
            where
                T: ::std::convert::TryInto<
                    ::std::option::Option<super::UrlscannerCreateScanV2BodyVisibility>,
                >,
                T::Error: ::std::fmt::Display,
            {
                self.visibility = value
                    .try_into()
                    .map_err(|e| format!("error converting supplied value for visibility: {e}"));
                self
            }
        }

        impl ::std::convert::TryFrom<UrlscannerCreateScanV2Body> for super::UrlscannerCreateScanV2Body {
            type Error = super::error::ConversionError;
            fn try_from(
                value: UrlscannerCreateScanV2Body,
            ) -> ::std::result::Result<Self, super::error::ConversionError> {
                Ok(Self {
                    country: value.country?,
                    custom_headers: value.custom_headers?,
                    customagent: value.customagent?,
                    referer: value.referer?,
                    screenshots_resolutions: value.screenshots_resolutions?,
                    url: value.url?,
                    visibility: value.visibility?,
                })
            }
        }

        impl ::std::convert::From<super::UrlscannerCreateScanV2Body> for UrlscannerCreateScanV2Body {
            fn from(value: super::UrlscannerCreateScanV2Body) -> Self {
                Self {
                    country: Ok(value.country),
                    custom_headers: Ok(value.custom_headers),
                    customagent: Ok(value.customagent),
                    referer: Ok(value.referer),
                    screenshots_resolutions: Ok(value.screenshots_resolutions),
                    url: Ok(value.url),
                    visibility: Ok(value.visibility),
                }
            }
        }

        #[derive(Clone, Debug)]
    pub enum UrlscannerCreateScanV2BodyCountry {
        #[serde(rename = "AF")]
        Af,
        #[serde(rename = "AL")]
        Al,
        #[serde(rename = "DZ")]
        Dz,
        #[serde(rename = "AD")]
        Ad,
        #[serde(rename = "AO")]
        Ao,
        #[serde(rename = "AG")]
        Ag,
        #[serde(rename = "AR")]
        Ar,
        #[serde(rename = "AM")]
        Am,
        #[serde(rename = "AU")]
        Au,
        #[serde(rename = "AT")]
        At,
        #[serde(rename = "AZ")]
        Az,
        #[serde(rename = "BH")]
        Bh,
        #[serde(rename = "BD")]
        Bd,
        #[serde(rename = "BB")]
        Bb,
        #[serde(rename = "BY")]
        By,
        #[serde(rename = "BE")]
        Be,
        #[serde(rename = "BZ")]
        Bz,
        #[serde(rename = "BJ")]
        Bj,
        #[serde(rename = "BM")]
        Bm,
        #[serde(rename = "BT")]
        Bt,
        #[serde(rename = "BO")]
        Bo,
        #[serde(rename = "BA")]
        Ba,
        #[serde(rename = "BW")]
        Bw,
        #[serde(rename = "BR")]
        Br,
        #[serde(rename = "BN")]
        Bn,
        #[serde(rename = "BG")]
        Bg,
        #[serde(rename = "BF")]
        Bf,
        #[serde(rename = "BI")]
        Bi,
        #[serde(rename = "KH")]
        Kh,
        #[serde(rename = "CM")]
        Cm,
        #[serde(rename = "CA")]
        Ca,
        #[serde(rename = "CV")]
        Cv,
        #[serde(rename = "KY")]
        Ky,
        #[serde(rename = "CF")]
        Cf,
        #[serde(rename = "TD")]
        Td,
        #[serde(rename = "CL")]
        Cl,
        #[serde(rename = "CN")]
        Cn,
        #[serde(rename = "CO")]
        Co,
        #[serde(rename = "KM")]
        Km,
        #[serde(rename = "CG")]
        Cg,
        #[serde(rename = "CR")]
        Cr,
        #[serde(rename = "CI")]
        Ci,
        #[serde(rename = "HR")]
        Hr,
        #[serde(rename = "CU")]
        Cu,
        #[serde(rename = "CY")]
        Cy,
        #[serde(rename = "CZ")]
        Cz,
        #[serde(rename = "CD")]
        Cd,
        #[serde(rename = "DK")]
        Dk,
        #[serde(rename = "DJ")]
        Dj,
        #[serde(rename = "DM")]
        Dm,
        #[serde(rename = "DO")]
        Do,
        #[serde(rename = "EC")]
        Ec,
        #[serde(rename = "EG")]
        Eg,
        #[serde(rename = "SV")]
        Sv,
        #[serde(rename = "GQ")]
        Gq,
        #[serde(rename = "ER")]
        Er,
        #[serde(rename = "EE")]
        Ee,
        #[serde(rename = "SZ")]
        Sz,
        #[serde(rename = "ET")]
        Et,
        #[serde(rename = "FJ")]
        Fj,
        #[serde(rename = "FI")]
        Fi,
        #[serde(rename = "FR")]
        Fr,
        #[serde(rename = "GA")]
        Ga,
        #[serde(rename = "GE")]
        Ge,
        #[serde(rename = "DE")]
        De,
        #[serde(rename = "GH")]
        Gh,
        #[serde(rename = "GR")]
        Gr,
        #[serde(rename = "GL")]
        Gl,
        #[serde(rename = "GD")]
        Gd,
        #[serde(rename = "GT")]
        Gt,
        #[serde(rename = "GN")]
        Gn,
        #[serde(rename = "GW")]
        Gw,
        #[serde(rename = "GY")]
        Gy,
        #[serde(rename = "HT")]
        Ht,
        #[serde(rename = "HN")]
        Hn,
        #[serde(rename = "HU")]
        Hu,
        #[serde(rename = "IS")]
        Is,
        #[serde(rename = "ID")]
        Id,
        #[serde(rename = "IR")]
        Ir,
        #[serde(rename = "IQ")]
        Iq,
        #[serde(rename = "IE")]
        Ie,
        #[serde(rename = "IL")]
        Il,
        #[serde(rename = "IT")]
        It,
        #[serde(rename = "JM")]
        Jm,
        #[serde(rename = "JP")]
        Jp,
        #[serde(rename = "JO")]
        Jo,
        #[serde(rename = "KZ")]
        Kz,
        #[serde(rename = "KE")]
        Ke,
        #[serde(rename = "KI")]
        Ki,
        #[serde(rename = "KW")]
        Kw,
        #[serde(rename = "KG")]
        Kg,
        #[serde(rename = "LA")]
        La,
        #[serde(rename = "LV")]
        Lv,
        #[serde(rename = "LB")]
        Lb,
        #[serde(rename = "LS")]
        Ls,
        #[serde(rename = "LR")]
        Lr,
        #[serde(rename = "LY")]
        Ly,
        #[serde(rename = "LI")]
        Li,
        #[serde(rename = "LT")]
        Lt,
        #[serde(rename = "LU")]
        Lu,
        #[serde(rename = "MO")]
        Mo,
        #[serde(rename = "MG")]
        Mg,
        #[serde(rename = "MW")]
        Mw,
        #[serde(rename = "MY")]
        My,
        #[serde(rename = "MV")]
        Mv,
        #[serde(rename = "ML")]
        Ml,
        #[serde(rename = "MR")]
        Mr,
        #[serde(rename = "MU")]
        Mu,
        #[serde(rename = "MX")]
        Mx,
        #[serde(rename = "FM")]
        Fm,
        #[serde(rename = "MD")]
        Md,
        #[serde(rename = "MC")]
        Mc,
        #[serde(rename = "MN")]
        Mn,
        #[serde(rename = "MS")]
        Ms,
        #[serde(rename = "MA")]
        Ma,
        #[serde(rename = "MZ")]
        Mz,
        #[serde(rename = "MM")]
        Mm,
        #[serde(rename = "NA")]
        Na,
        #[serde(rename = "NR")]
        Nr,
        #[serde(rename = "NP")]
        Np,
        #[serde(rename = "NL")]
        Nl,
        #[serde(rename = "NZ")]
        Nz,
        #[serde(rename = "NI")]
        Ni,
        #[serde(rename = "NE")]
        Ne,
        #[serde(rename = "NG")]
        Ng,
        #[serde(rename = "KP")]
        Kp,
        #[serde(rename = "MK")]
        Mk,
        #[serde(rename = "NO")]
        No,
        #[serde(rename = "OM")]
        Om,
        #[serde(rename = "PK")]
        Pk,
        #[serde(rename = "PS")]
        Ps,
        #[serde(rename = "PA")]
        Pa,
        #[serde(rename = "PG")]
        Pg,
        #[serde(rename = "PY")]
        Py,
        #[serde(rename = "PE")]
        Pe,
        #[serde(rename = "PH")]
        Ph,
        #[serde(rename = "PL")]
        Pl,
        #[serde(rename = "PT")]
        Pt,
        #[serde(rename = "QA")]
        Qa,
        #[serde(rename = "RO")]
        Ro,
        #[serde(rename = "RU")]
        Ru,
        #[serde(rename = "RW")]
        Rw,
        #[serde(rename = "SH")]
        Sh,
        #[serde(rename = "KN")]
        Kn,
        #[serde(rename = "LC")]
        Lc,
        #[serde(rename = "VC")]
        Vc,
        #[serde(rename = "WS")]
        Ws,
        #[serde(rename = "SM")]
        Sm,
        #[serde(rename = "ST")]
        St,
        #[serde(rename = "SA")]
        Sa,
        #[serde(rename = "SN")]
        Sn,
        #[serde(rename = "RS")]
        Rs,
        #[serde(rename = "SC")]
        Sc,
        #[serde(rename = "SL")]
        Sl,
        #[serde(rename = "SK")]
        Sk,
        #[serde(rename = "SI")]
        Si,
        #[serde(rename = "SB")]
        Sb,
        #[serde(rename = "SO")]
        So,
        #[serde(rename = "ZA")]
        Za,
        #[serde(rename = "KR")]
        Kr,
        #[serde(rename = "SS")]
        Ss,
        #[serde(rename = "ES")]
        Es,
        #[serde(rename = "LK")]
        Lk,
        #[serde(rename = "SD")]
        Sd,
        #[serde(rename = "SR")]
        Sr,
        #[serde(rename = "SE")]
        Se,
        #[serde(rename = "CH")]
        Ch,
        #[serde(rename = "SY")]
        Sy,
        #[serde(rename = "TW")]
        Tw,
        #[serde(rename = "TJ")]
        Tj,
        #[serde(rename = "TZ")]
        Tz,
        #[serde(rename = "TH")]
        Th,
        #[serde(rename = "BS")]
        Bs,
        #[serde(rename = "GM")]
        Gm,
        #[serde(rename = "TL")]
        Tl,
        #[serde(rename = "TG")]
        Tg,
        #[serde(rename = "TO")]
        To,
        #[serde(rename = "TT")]
        Tt,
        #[serde(rename = "TN")]
        Tn,
        #[serde(rename = "TR")]
        Tr,
        #[serde(rename = "TM")]
        Tm,
        #[serde(rename = "UG")]
        Ug,
        #[serde(rename = "UA")]
        Ua,
        #[serde(rename = "AE")]
        Ae,
        #[serde(rename = "GB")]
        Gb,
        #[serde(rename = "US")]
        Us,
        #[serde(rename = "UY")]
        Uy,
        #[serde(rename = "UZ")]
        Uz,
        #[serde(rename = "VU")]
        Vu,
        #[serde(rename = "VE")]
        Ve,
        #[serde(rename = "VN")]
        Vn,
        #[serde(rename = "YE")]
        Ye,
        #[serde(rename = "ZM")]
        Zm,
        #[serde(rename = "ZW")]
        Zw,
    }

    impl ::std::fmt::Display for UrlscannerCreateScanV2BodyCountry {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Af => f.write_str("AF"),
                Self::Al => f.write_str("AL"),
                Self::Dz => f.write_str("DZ"),
                Self::Ad => f.write_str("AD"),
                Self::Ao => f.write_str("AO"),
                Self::Ag => f.write_str("AG"),
                Self::Ar => f.write_str("AR"),
                Self::Am => f.write_str("AM"),
                Self::Au => f.write_str("AU"),
                Self::At => f.write_str("AT"),
                Self::Az => f.write_str("AZ"),
                Self::Bh => f.write_str("BH"),
                Self::Bd => f.write_str("BD"),
                Self::Bb => f.write_str("BB"),
                Self::By => f.write_str("BY"),
                Self::Be => f.write_str("BE"),
                Self::Bz => f.write_str("BZ"),
                Self::Bj => f.write_str("BJ"),
                Self::Bm => f.write_str("BM"),
                Self::Bt => f.write_str("BT"),
                Self::Bo => f.write_str("BO"),
                Self::Ba => f.write_str("BA"),
                Self::Bw => f.write_str("BW"),
                Self::Br => f.write_str("BR"),
                Self::Bn => f.write_str("BN"),
                Self::Bg => f.write_str("BG"),
                Self::Bf => f.write_str("BF"),
                Self::Bi => f.write_str("BI"),
                Self::Kh => f.write_str("KH"),
                Self::Cm => f.write_str("CM"),
                Self::Ca => f.write_str("CA"),
                Self::Cv => f.write_str("CV"),
                Self::Ky => f.write_str("KY"),
                Self::Cf => f.write_str("CF"),
                Self::Td => f.write_str("TD"),
                Self::Cl => f.write_str("CL"),
                Self::Cn => f.write_str("CN"),
                Self::Co => f.write_str("CO"),
                Self::Km => f.write_str("KM"),
                Self::Cg => f.write_str("CG"),
                Self::Cr => f.write_str("CR"),
                Self::Ci => f.write_str("CI"),
                Self::Hr => f.write_str("HR"),
                Self::Cu => f.write_str("CU"),
                Self::Cy => f.write_str("CY"),
                Self::Cz => f.write_str("CZ"),
                Self::Cd => f.write_str("CD"),
                Self::Dk => f.write_str("DK"),
                Self::Dj => f.write_str("DJ"),
                Self::Dm => f.write_str("DM"),
                Self::Do => f.write_str("DO"),
                Self::Ec => f.write_str("EC"),
                Self::Eg => f.write_str("EG"),
                Self::Sv => f.write_str("SV"),
                Self::Gq => f.write_str("GQ"),
                Self::Er => f.write_str("ER"),
                Self::Ee => f.write_str("EE"),
                Self::Sz => f.write_str("SZ"),
                Self::Et => f.write_str("ET"),
                Self::Fj => f.write_str("FJ"),
                Self::Fi => f.write_str("FI"),
                Self::Fr => f.write_str("FR"),
                Self::Ga => f.write_str("GA"),
                Self::Ge => f.write_str("GE"),
                Self::De => f.write_str("DE"),
                Self::Gh => f.write_str("GH"),
                Self::Gr => f.write_str("GR"),
                Self::Gl => f.write_str("GL"),
                Self::Gd => f.write_str("GD"),
                Self::Gt => f.write_str("GT"),
                Self::Gn => f.write_str("GN"),
                Self::Gw => f.write_str("GW"),
                Self::Gy => f.write_str("GY"),
                Self::Ht => f.write_str("HT"),
                Self::Hn => f.write_str("HN"),
                Self::Hu => f.write_str("HU"),
                Self::Is => f.write_str("IS"),
                Self::Id => f.write_str("ID"),
                Self::Ir => f.write_str("IR"),
                Self::Iq => f.write_str("IQ"),
                Self::Ie => f.write_str("IE"),
                Self::Il => f.write_str("IL"),
                Self::It => f.write_str("IT"),
                Self::Jm => f.write_str("JM"),
                Self::Jp => f.write_str("JP"),
                Self::Jo => f.write_str("JO"),
                Self::Kz => f.write_str("KZ"),
                Self::Ke => f.write_str("KE"),
                Self::Ki => f.write_str("KI"),
                Self::Kw => f.write_str("KW"),
                Self::Kg => f.write_str("KG"),
                Self::La => f.write_str("LA"),
                Self::Lv => f.write_str("LV"),
                Self::Lb => f.write_str("LB"),
                Self::Ls => f.write_str("LS"),
                Self::Lr => f.write_str("LR"),
                Self::Ly => f.write_str("LY"),
                Self::Li => f.write_str("LI"),
                Self::Lt => f.write_str("LT"),
                Self::Lu => f.write_str("LU"),
                Self::Mo => f.write_str("MO"),
                Self::Mg => f.write_str("MG"),
                Self::Mw => f.write_str("MW"),
                Self::My => f.write_str("MY"),
                Self::Mv => f.write_str("MV"),
                Self::Ml => f.write_str("ML"),
                Self::Mr => f.write_str("MR"),
                Self::Mu => f.write_str("MU"),
                Self::Mx => f.write_str("MX"),
                Self::Fm => f.write_str("FM"),
                Self::Md => f.write_str("MD"),
                Self::Mc => f.write_str("MC"),
                Self::Mn => f.write_str("MN"),
                Self::Ms => f.write_str("MS"),
                Self::Ma => f.write_str("MA"),
                Self::Mz => f.write_str("MZ"),
                Self::Mm => f.write_str("MM"),
                Self::Na => f.write_str("NA"),
                Self::Nr => f.write_str("NR"),
                Self::Np => f.write_str("NP"),
                Self::Nl => f.write_str("NL"),
                Self::Nz => f.write_str("NZ"),
                Self::Ni => f.write_str("NI"),
                Self::Ne => f.write_str("NE"),
                Self::Ng => f.write_str("NG"),
                Self::Kp => f.write_str("KP"),
                Self::Mk => f.write_str("MK"),
                Self::No => f.write_str("NO"),
                Self::Om => f.write_str("OM"),
                Self::Pk => f.write_str("PK"),
                Self::Ps => f.write_str("PS"),
                Self::Pa => f.write_str("PA"),
                Self::Pg => f.write_str("PG"),
                Self::Py => f.write_str("PY"),
                Self::Pe => f.write_str("PE"),
                Self::Ph => f.write_str("PH"),
                Self::Pl => f.write_str("PL"),
                Self::Pt => f.write_str("PT"),
                Self::Qa => f.write_str("QA"),
                Self::Ro => f.write_str("RO"),
                Self::Ru => f.write_str("RU"),
                Self::Rw => f.write_str("RW"),
                Self::Sh => f.write_str("SH"),
                Self::Kn => f.write_str("KN"),
                Self::Lc => f.write_str("LC"),
                Self::Vc => f.write_str("VC"),
                Self::Ws => f.write_str("WS"),
                Self::Sm => f.write_str("SM"),
                Self::St => f.write_str("ST"),
                Self::Sa => f.write_str("SA"),
                Self::Sn => f.write_str("SN"),
                Self::Rs => f.write_str("RS"),
                Self::Sc => f.write_str("SC"),
                Self::Sl => f.write_str("SL"),
                Self::Sk => f.write_str("SK"),
                Self::Si => f.write_str("SI"),
                Self::Sb => f.write_str("SB"),
                Self::So => f.write_str("SO"),
                Self::Za => f.write_str("ZA"),
                Self::Kr => f.write_str("KR"),
                Self::Ss => f.write_str("SS"),
                Self::Es => f.write_str("ES"),
                Self::Lk => f.write_str("LK"),
                Self::Sd => f.write_str("SD"),
                Self::Sr => f.write_str("SR"),
                Self::Se => f.write_str("SE"),
                Self::Ch => f.write_str("CH"),
                Self::Sy => f.write_str("SY"),
                Self::Tw => f.write_str("TW"),
                Self::Tj => f.write_str("TJ"),
                Self::Tz => f.write_str("TZ"),
                Self::Th => f.write_str("TH"),
                Self::Bs => f.write_str("BS"),
                Self::Gm => f.write_str("GM"),
                Self::Tl => f.write_str("TL"),
                Self::Tg => f.write_str("TG"),
                Self::To => f.write_str("TO"),
                Self::Tt => f.write_str("TT"),
                Self::Tn => f.write_str("TN"),
                Self::Tr => f.write_str("TR"),
                Self::Tm => f.write_str("TM"),
                Self::Ug => f.write_str("UG"),
                Self::Ua => f.write_str("UA"),
                Self::Ae => f.write_str("AE"),
                Self::Gb => f.write_str("GB"),
                Self::Us => f.write_str("US"),
                Self::Uy => f.write_str("UY"),
                Self::Uz => f.write_str("UZ"),
                Self::Vu => f.write_str("VU"),
                Self::Ve => f.write_str("VE"),
                Self::Vn => f.write_str("VN"),
                Self::Ye => f.write_str("YE"),
                Self::Zm => f.write_str("ZM"),
                Self::Zw => f.write_str("ZW"),
            }
        }
    }

    impl ::std::str::FromStr for UrlscannerCreateScanV2BodyCountry {
        type Err = crate::urlscanner::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::urlscanner::types::error::ConversionError> {
            match value {
                "AF" => Ok(Self::Af),
                "AL" => Ok(Self::Al),
                "DZ" => Ok(Self::Dz),
                "AD" => Ok(Self::Ad),
                "AO" => Ok(Self::Ao),
                "AG" => Ok(Self::Ag),
                "AR" => Ok(Self::Ar),
                "AM" => Ok(Self::Am),
                "AU" => Ok(Self::Au),
                "AT" => Ok(Self::At),
                "AZ" => Ok(Self::Az),
                "BH" => Ok(Self::Bh),
                "BD" => Ok(Self::Bd),
                "BB" => Ok(Self::Bb),
                "BY" => Ok(Self::By),
                "BE" => Ok(Self::Be),
                "BZ" => Ok(Self::Bz),
                "BJ" => Ok(Self::Bj),
                "BM" => Ok(Self::Bm),
                "BT" => Ok(Self::Bt),
                "BO" => Ok(Self::Bo),
                "BA" => Ok(Self::Ba),
                "BW" => Ok(Self::Bw),
                "BR" => Ok(Self::Br),
                "BN" => Ok(Self::Bn),
                "BG" => Ok(Self::Bg),
                "BF" => Ok(Self::Bf),
                "BI" => Ok(Self::Bi),
                "KH" => Ok(Self::Kh),
                "CM" => Ok(Self::Cm),
                "CA" => Ok(Self::Ca),
                "CV" => Ok(Self::Cv),
                "KY" => Ok(Self::Ky),
                "CF" => Ok(Self::Cf),
                "TD" => Ok(Self::Td),
                "CL" => Ok(Self::Cl),
                "CN" => Ok(Self::Cn),
                "CO" => Ok(Self::Co),
                "KM" => Ok(Self::Km),
                "CG" => Ok(Self::Cg),
                "CR" => Ok(Self::Cr),
                "CI" => Ok(Self::Ci),
                "HR" => Ok(Self::Hr),
                "CU" => Ok(Self::Cu),
                "CY" => Ok(Self::Cy),
                "CZ" => Ok(Self::Cz),
                "CD" => Ok(Self::Cd),
                "DK" => Ok(Self::Dk),
                "DJ" => Ok(Self::Dj),
                "DM" => Ok(Self::Dm),
                "DO" => Ok(Self::Do),
                "EC" => Ok(Self::Ec),
                "EG" => Ok(Self::Eg),
                "SV" => Ok(Self::Sv),
                "GQ" => Ok(Self::Gq),
                "ER" => Ok(Self::Er),
                "EE" => Ok(Self::Ee),
                "SZ" => Ok(Self::Sz),
                "ET" => Ok(Self::Et),
                "FJ" => Ok(Self::Fj),
                "FI" => Ok(Self::Fi),
                "FR" => Ok(Self::Fr),
                "GA" => Ok(Self::Ga),
                "GE" => Ok(Self::Ge),
                "DE" => Ok(Self::De),
                "GH" => Ok(Self::Gh),
                "GR" => Ok(Self::Gr),
                "GL" => Ok(Self::Gl),
                "GD" => Ok(Self::Gd),
                "GT" => Ok(Self::Gt),
                "GN" => Ok(Self::Gn),
                "GW" => Ok(Self::Gw),
                "GY" => Ok(Self::Gy),
                "HT" => Ok(Self::Ht),
                "HN" => Ok(Self::Hn),
                "HU" => Ok(Self::Hu),
                "IS" => Ok(Self::Is),
                "ID" => Ok(Self::Id),
                "IR" => Ok(Self::Ir),
                "IQ" => Ok(Self::Iq),
                "IE" => Ok(Self::Ie),
                "IL" => Ok(Self::Il),
                "IT" => Ok(Self::It),
                "JM" => Ok(Self::Jm),
                "JP" => Ok(Self::Jp),
                "JO" => Ok(Self::Jo),
                "KZ" => Ok(Self::Kz),
                "KE" => Ok(Self::Ke),
                "KI" => Ok(Self::Ki),
                "KW" => Ok(Self::Kw),
                "KG" => Ok(Self::Kg),
                "LA" => Ok(Self::La),
                "LV" => Ok(Self::Lv),
                "LB" => Ok(Self::Lb),
                "LS" => Ok(Self::Ls),
                "LR" => Ok(Self::Lr),
                "LY" => Ok(Self::Ly),
                "LI" => Ok(Self::Li),
                "LT" => Ok(Self::Lt),
                "LU" => Ok(Self::Lu),
                "MO" => Ok(Self::Mo),
                "MG" => Ok(Self::Mg),
                "MW" => Ok(Self::Mw),
                "MY" => Ok(Self::My),
                "MV" => Ok(Self::Mv),
                "ML" => Ok(Self::Ml),
                "MR" => Ok(Self::Mr),
                "MU" => Ok(Self::Mu),
                "MX" => Ok(Self::Mx),
                "FM" => Ok(Self::Fm),
                "MD" => Ok(Self::Md),
                "MC" => Ok(Self::Mc),
                "MN" => Ok(Self::Mn),
                "MS" => Ok(Self::Ms),
                "MA" => Ok(Self::Ma),
                "MZ" => Ok(Self::Mz),
                "MM" => Ok(Self::Mm),
                "NA" => Ok(Self::Na),
                "NR" => Ok(Self::Nr),
                "NP" => Ok(Self::Np),
                "NL" => Ok(Self::Nl),
                "NZ" => Ok(Self::Nz),
                "NI" => Ok(Self::Ni),
                "NE" => Ok(Self::Ne),
                "NG" => Ok(Self::Ng),
                "KP" => Ok(Self::Kp),
                "MK" => Ok(Self::Mk),
                "NO" => Ok(Self::No),
                "OM" => Ok(Self::Om),
                "PK" => Ok(Self::Pk),
                "PS" => Ok(Self::Ps),
                "PA" => Ok(Self::Pa),
                "PG" => Ok(Self::Pg),
                "PY" => Ok(Self::Py),
                "PE" => Ok(Self::Pe),
                "PH" => Ok(Self::Ph),
                "PL" => Ok(Self::Pl),
                "PT" => Ok(Self::Pt),
                "QA" => Ok(Self::Qa),
                "RO" => Ok(Self::Ro),
                "RU" => Ok(Self::Ru),
                "RW" => Ok(Self::Rw),
                "SH" => Ok(Self::Sh),
                "KN" => Ok(Self::Kn),
                "LC" => Ok(Self::Lc),
                "VC" => Ok(Self::Vc),
                "WS" => Ok(Self::Ws),
                "SM" => Ok(Self::Sm),
                "ST" => Ok(Self::St),
                "SA" => Ok(Self::Sa),
                "SN" => Ok(Self::Sn),
                "RS" => Ok(Self::Rs),
                "SC" => Ok(Self::Sc),
                "SL" => Ok(Self::Sl),
                "SK" => Ok(Self::Sk),
                "SI" => Ok(Self::Si),
                "SB" => Ok(Self::Sb),
                "SO" => Ok(Self::So),
                "ZA" => Ok(Self::Za),
                "KR" => Ok(Self::Kr),
                "SS" => Ok(Self::Ss),
                "ES" => Ok(Self::Es),
                "LK" => Ok(Self::Lk),
                "SD" => Ok(Self::Sd),
                "SR" => Ok(Self::Sr),
                "SE" => Ok(Self::Se),
                "CH" => Ok(Self::Ch),
                "SY" => Ok(Self::Sy),
                "TW" => Ok(Self::Tw),
                "TJ" => Ok(Self::Tj),
                "TZ" => Ok(Self::Tz),
                "TH" => Ok(Self::Th),
                "BS" => Ok(Self::Bs),
                "GM" => Ok(Self::Gm),
                "TL" => Ok(Self::Tl),
                "TG" => Ok(Self::Tg),
                "TO" => Ok(Self::To),
                "TT" => Ok(Self::Tt),
                "TN" => Ok(Self::Tn),
                "TR" => Ok(Self::Tr),
                "TM" => Ok(Self::Tm),
                "UG" => Ok(Self::Ug),
                "UA" => Ok(Self::Ua),
                "AE" => Ok(Self::Ae),
                "GB" => Ok(Self::Gb),
                "US" => Ok(Self::Us),
                "UY" => Ok(Self::Uy),
                "UZ" => Ok(Self::Uz),
                "VU" => Ok(Self::Vu),
                "VE" => Ok(Self::Ve),
                "VN" => Ok(Self::Vn),
                "YE" => Ok(Self::Ye),
                "ZM" => Ok(Self::Zm),
                "ZW" => Ok(Self::Zw),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for UrlscannerCreateScanV2BodyCountry {
        type Error = crate::urlscanner::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::urlscanner::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for UrlscannerCreateScanV2BodyCountry {
        type Error = crate::urlscanner::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::urlscanner::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for UrlscannerCreateScanV2BodyCountry {
        type Error = crate::urlscanner::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::urlscanner::types::error::ConversionError> {
            value.parse()
        }
    }

    ///`UrlscannerCreateScanV2BodyCustomagent`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 4096
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct UrlscannerCreateScanV2BodyCustomagent(::std::string::String);

    impl ::std::ops::Deref for UrlscannerCreateScanV2BodyCustomagent {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<UrlscannerCreateScanV2BodyCustomagent> for ::std::string::String {
        fn from(value: UrlscannerCreateScanV2BodyCustomagent) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for UrlscannerCreateScanV2BodyCustomagent {
        type Err = crate::urlscanner::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::urlscanner::types::error::ConversionError> {
            if value.chars().count() > 4096usize {
                return Err("longer than 4096 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for UrlscannerCreateScanV2BodyCustomagent {
        type Error = crate::urlscanner::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::urlscanner::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for UrlscannerCreateScanV2BodyCustomagent {
        type Error = crate::urlscanner::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::urlscanner::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for UrlscannerCreateScanV2BodyCustomagent {
        type Error = crate::urlscanner::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::urlscanner::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for UrlscannerCreateScanV2BodyCustomagent {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::urlscanner::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }

    ///`UrlscannerCreateScanV2BodyReferer`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "maxLength": 4096
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
    #[serde(transparent)]
    pub struct UrlscannerCreateScanV2BodyReferer(::std::string::String);

    impl ::std::ops::Deref for UrlscannerCreateScanV2BodyReferer {
        type Target = ::std::string::String;
        fn deref(&self) -> &::std::string::String {
            &self.0
        }
    }

    impl ::std::convert::From<UrlscannerCreateScanV2BodyReferer> for ::std::string::String {
        fn from(value: UrlscannerCreateScanV2BodyReferer) -> Self {
            value.0
        }
    }

    impl ::std::str::FromStr for UrlscannerCreateScanV2BodyReferer {
        type Err = crate::urlscanner::types::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, crate::urlscanner::types::error::ConversionError> {
            if value.chars().count() > 4096usize {
                return Err("longer than 4096 characters".into());
            }
            Ok(Self(value.to_string()))
        }
    }

    impl ::std::convert::TryFrom<&str> for UrlscannerCreateScanV2BodyReferer {
        type Error = crate::urlscanner::types::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, crate::urlscanner::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for UrlscannerCreateScanV2BodyReferer {
        type Error = crate::urlscanner::types::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, crate::urlscanner::types::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for UrlscannerCreateScanV2BodyReferer {
        type Error = crate::urlscanner::types::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, crate::urlscanner::types::error::ConversionError> {
            value.parse()
        }
    }

    impl<'de> ::serde::Deserialize<'de> for UrlscannerCreateScanV2BodyReferer {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            ::std::string::String::deserialize(deserializer)?
                .parse()
                .map_err(|e: crate::urlscanner::types::error::ConversionError| {
                    <D::Error as ::serde::de::Error>::custom(e.to_string())
                })
        }
    }
