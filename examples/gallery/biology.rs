//! The pages `alignment`, `membrane`, `phylogeny` and `pedigree`: notations of biology
//! (`biological-notation@v1`). The sequences and the crossings of the membrane are the ones that UniProt
//! lists under P69905, P01958, P68871, P02062, P02185, P02208 and P02945; the ages of the apes and
//! monkeys are rounded. The family is made up.

use rune::El;
use rune_kit_extended::model::biology::{
    Affection, Alignment, Membrane, Molecule, Pedigree, Person, Phylogeny, Sequence, Sex, Twins,
    Union,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::biology::{
    AlignmentState, MembraneState, NotationView, PedigreeState, PhylogenyState,
};

use super::pages::Page;
use super::patterns::button;
use super::{Gallery, export, layout};

/// Six globins of 141 to 153 residues, placed below each other.
const GLOBINS: [(&str, &str); 6] = [
    (
        "Human α",
        "---------VLSPADKTNVKAAWGKVGA--HAGEYGAEALERMFLSFPTTKTYFPHF-DLS-----HGSAQVKGHGKKVADALT\
         NAVAHVDDMPNALSALSDLHAHKLRVDPVNFKLLSHCLLVTLAAHLPAEFTPAVHASLDKFLASVSTVLTSKYR-------",
    ),
    (
        "Horse α",
        "---------VLSAADKTNVKAAWSKVGG--HAGEYGAEALERMFLGFPTTKTYFPHF-DLS-----HGSAQVKAHGKKVGDALT\
         LAVGHLDDLPGALSNLSDLHAHKLRVDPVNFKLLSHCLLSTLAVHLPNDFTPAVHASLDKFLSSVSTVLTSKYR-------",
    ),
    (
        "Human β",
        "--------VHLTPEEKSAVTALWGKV----NVDEVGGEALGRLLVVYPWTQRFFESFGDLSTPDAVMGNPKVKAHGKKVLGAFS\
         DGLAHLDNLKGTFATLSELHCDKLHVDPENFRLLGNVLVCVLAHHFGKEFTPPVQAAYQKVVAGVANALAHKYH-------",
    ),
    (
        "Horse β",
        "--------VQLSGEEKAAVLALWDKV----NEEEVGGEALGRLLVVYPWTQRFFDSFGDLSNPGAVMGNPKVKAHGKKVLHSFG\
         EGVHHLDNLKGTFAALSELHCDKLHVDPENFRLLGNVLVVVLARHFGKDFTPELQASYQKVVAGVANALAHKYH-------",
    ),
    (
        "Whale myoglobin",
        "---------VLSEGEWQLVLHVWAKVEA--DVAGHGQDILIRLFKSHPETLEKFDRFKHLKTEAEMKASEDLKKHGVTVLTALG\
         AILKK-KGHHEAELKPLAQSHATKHKIPIKYLEFISEAIIHVLHSRHPGDFGADAQGAMNKALELFRKDIAAKYKELGYQG",
    ),
    (
        "Lamprey globin",
        "PIVDTGSVAPLSAAEKTKIRSAWAPVYS--TYETSGVDILVKFFTSTPAAQEFFPKFKGLTTADQLKKSADVRWHAERIINAVN\
         DAVASMDDTEKMSMKLRDLSGKHAKSFQVDPQYFKVLAAVIADTVAAG---------DAGFEKLMSMICILLRSAY-----",
    ),
];

/// Bacteriorhodopsin, which crosses the membrane of salt-loving archaea seven times.
const PUMP: &str = "\
    QAQITGRPEWIWLALGTALMGLGTLYFLVKGMGVSDPDAKKFYAITTLVPAIAFTMYLSMLLGYGLTMVPFGGEQNPIYW\
    ARYADWLFTTPLLLLDLALLVDADQGTILALVGADGIMIGTGLVGALTKVYSYRFVWWAISTAAMLYILYVLFFGFTSKA\
    ESMRPEVASTFKVLRNVTVVLWSAYPVVWLIGSEGAGIVPLNIETLLFMVLDVSAKVGFGLILLRSRAIFGEAEAPEPSA\
    GDGAAATSD";
const CROSSINGS: &str = "o10-29i44-62o79-96i108-127o135-154i173-191o204-223i";

/// Lengths in millions of years.
const PRIMATES: &str = "((((((((Homo_sapiens:6.5,(Pan_troglodytes:2,Pan_paniscus:2)Pan:4.5)Hominini:2.5,\
    Gorilla_gorilla:9)Homininae:7,(Pongo_abelii:1,Pongo_pygmaeus:1)Pongo:15)Hominidae:4,\
    (Hylobates_lar:7,Symphalangus_syndactylus:7)Hylobatidae:13)Hominoidea:9,\
    ((Macaca_mulatta:12,Papio_anubis:12)Papionini:6,Colobus_guereza:18)Cercopithecidae:11)\
    Catarrhini:14,((Callithrix_jacchus:19,Saimiri_sciureus:19)Cebidae:3,\
    Ateles_geoffroyi:22)Platyrrhini:21)Simiiformes:26,Carlito_syrichta:69)Haplorhini:5,\
    (Lemur_catta:59,(Loris_tardigradus:37,Otolemur_garnettii:37)Lorisiformes:22)Strepsirrhini:15)\
    Primates;";

/// The tips of the large tree.
const MANY: u32 = 4_096;

/// The state of the pages.
pub struct Biology {
    globins: AlignmentState,
    pump: MembraneState,
    descent: PhylogenyState,
    large: bool,
    family: PedigreeState,
}

/// A made-up tree whose branches split evenly.
fn many(count: u32, first: u32) -> String {
    let length = 1 + (first * 7 + count) % 9;
    if count == 1 {
        return format!("Sample_{}:{length}", first + 1);
    }
    let half = count / 2;
    let (one, other) = (many(half, first), many(count - half, first + half));
    format!("({one},{other}):{length}")
}

fn family() -> Option<Pedigree> {
    use Affection::{Affected, Carrier};
    use Sex::{Female, Male, Unknown};
    let person = Person::new;
    let persons = vec![
        person("Alma", Female)
            .affection(Carrier)
            .deceased()
            .note("1912 to 1990"),
        person("Bruno", Male).deceased().note("1908 to 1981"),
        person("Clara", Female).affection(Carrier).note("born 1936"),
        person("David", Male).note("born 1931"),
        person("Emil", Male).affection(Carrier).note("born 1939"),
        person("Frida", Female).note("born 1941"),
        person("Greta", Female).note("born 1944"),
        person("Hugo", Male).affection(Carrier).note("born 1962"),
        person("Ines", Female).note("born 1965"),
        person("Jana", Female).affection(Carrier).note("born 1967"),
        person("Kurt", Male).note("born 1970"),
        person("Lina", Female)
            .affection(Affected)
            .proband()
            .note("born 1994"),
        person("Mats", Male)
            .affection(Affected)
            .deceased()
            .note("1996 to 2011"),
        person("Nele", Female).note("born 1999"),
        person("Nora", Female).note("born 1999"),
        person("Child", Unknown).affection(Affection::Unknown),
    ];
    let unions = vec![
        Union::new("Bruno", "Alma").children(["Clara", "Emil", "Greta"]),
        Union::new("David", "Clara").children(["Ines", "Hugo"]),
        Union::new("Emil", "Frida").children(["Jana", "Kurt"]),
        Union::new("Hugo", "Jana")
            .children(["Lina", "Mats", "Nele", "Nora", "Child"])
            .related(),
    ];
    Pedigree::new(persons, unions, vec![Twins::new(["Nele", "Nora"], true)]).ok()
}

impl Biology {
    /// The pages as they are first shown. `None` would be a mistake in this file.
    pub fn new() -> Option<Biology> {
        let globins = GLOBINS.map(|(name, residues)| Sequence::new(name, residues));
        let globins = Alignment::new(Molecule::Protein, globins.to_vec()).ok()?;
        let pump = Membrane::parse(PUMP, CROSSINGS).ok()?;
        Some(Biology {
            globins: AlignmentState::new("globins", globins).with_logo(true),
            pump: MembraneState::new("pump", pump),
            descent: PhylogenyState::new("descent", Phylogeny::parse(PRIMATES).ok()?),
            large: false,
            family: PedigreeState::new("family", family()?),
        })
    }

    fn change_tree(&mut self) {
        let large = !self.large;
        let text = if large {
            many(MANY, 0) + ";"
        } else {
            PRIMATES.to_owned()
        };
        if let Ok(tree) = Phylogeny::parse(&text) {
            self.descent.set_phylogeny(tree);
            self.large = large;
        }
    }
}

/// The state of the pages, which ask only while it is there.
fn own(g: &Gallery) -> &Biology {
    g.biology.as_ref().unwrap_or_else(|| unreachable!())
}

fn own_mut(g: &mut Gallery) -> &mut Biology {
    g.biology.as_mut().unwrap_or_else(|| unreachable!())
}

/// One of the four pages.
pub(super) fn page(state: &Gallery, k: &Kit, page: Page) -> El {
    let Some(biology) = &state.biology else {
        return rune::col();
    };
    macro_rules! shown {
        ($name:literal, $field:ident) => {{
            let view = NotationView::new($name, |g| &own(g).$field, |g| &mut own_mut(g).$field)
                .build_in(state, k, &mut state.standard.layers.borrow_mut());
            export::on(state, k, stringify!($field), |g| &own(g).$field, view)
        }};
    }
    let (controls, note, view) = match page {
        Page::Alignment => {
            let note = "Globins that carry oxygen in the blood and in muscles";
            (None, note, shown!("Globins", globins))
        }
        Page::Membrane => {
            let note = "Bacteriorhodopsin; lysine 216 holds the retinal that catches the light";
            (None, note, shown!("Bacteriorhodopsin", pump))
        }
        Page::Phylogeny => {
            let label = if biology.large {
                "Show the primates"
            } else {
                "Show 4,096 samples"
            };
            let change = button(k, "descent-large", label, |g| own_mut(g).change_tree());
            let note = if biology.large {
                "A made-up tree"
            } else {
                "Lengths in millions of years, rounded"
            };
            (
                Some(layout::controls(k, [change])),
                note,
                shown!("Tree", descent),
            )
        }
        _ => (
            None,
            "A made-up family with a recessive condition",
            shown!("Family", family),
        ),
    };
    let note = layout::status(k, "biology-note", note);
    layout::told(k, controls, note, layout::panel(k, view), None)
}
