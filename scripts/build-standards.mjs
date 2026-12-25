// Generates standards.html and fr/standards.html:
//   node scripts/build-standards.mjs [outDir]
// The standards, laws and frameworks around software carbon, and where Perf Sentinel stands
// for each. Every obligation was read in its official text, linked in the sources section:
// a threshold that changes changes here. The RGESN has its own page, build-rgesn.mjs.
import { pathToFileURL } from 'node:url';
import { contents, intro, link, section, verdictTable, writePages } from './evaluation-kit.mjs';

const SCI = 'https://sci.greensoftware.foundation/';
const GHG = 'https://ghgprotocol.org/';
const BEGES = 'https://www.legifrance.gouv.fr/codes/section_lc/LEGITEXT000006074220/LEGISCTA000022476850#LEGIARTI000051559662';
const REEN = 'https://www.legifrance.gouv.fr/jorf/id/JORFTEXT000044327272';
const CSRD = 'https://oeil.europarl.europa.eu/oeil/fr/procedure-document-summary/pdf?id=1890047';
const ADEME = 'https://librairie.ademe.fr/economie-circulaire-et-dechets/9434-referentiel-par-categorie-de-produit-rcp-des-applicatifs-numeriques.html';
const ISSUES = 'https://github.com/Institut-du-Numerique-Responsable/perf-sentinel/issues';

export function standardsMain(lang) {
  const t = (fr, en) => (lang === 'fr' ? fr : en);
  const list = (items, cls) => `<ul class="${cls}">${items.map((i) => `<li>${i}</li>`).join('')}</ul>`;
  const doc = (fr, en, text) => link(t(`/docs/fr/${fr}`, `/docs/${en}`), text);
  const rgesn = link(t('/fr/rgesn', '/rgesn'), t('Voir la page RGESN', 'See the RGESN page'));

  const heads = [t('Ce que c’est', 'What it is'), t('Qui est concerné', 'Who is concerned'), t('Place de Perf Sentinel', 'Where Perf Sentinel stands')];
  // [name, what it is, who, verdict, place]
  const methods = [
    ['SCI (ISO/IEC 21031)', t('Une méthode pour chiffrer le carbone d’un logiciel.', 'A method to put a carbon figure on software.'), t('Toute équipe, si elle le souhaite.', 'Any team, if it wants to.'), 'full', t('Méthode suivie pour le calcul', 'The method our calculation follows')],
    ['GHG Protocol', t('Les règles internationales de comptabilité des gaz à effet de serre.', 'The international rules for greenhouse gas accounting.'), t('Toute organisation, si elle le souhaite.', 'Any organisation, if it wants to.'), 'half', t('Sert à calculer nos fourchettes, pas à faire un inventaire', 'Used to compute our ranges, not to build an inventory')],
    [t('Référentiel ADEME des applicatifs', 'ADEME rules for applications'), t('La méthode française pour chiffrer l’impact d’un applicatif sur tout son cycle de vie, publiée en juin 2026.', 'The French method to put a figure on the impact of an application over its whole life cycle, published in June 2026.'), t('Toute équipe, si elle le souhaite.', 'Any team, if it wants to.'), 'half', t('Peut fournir une partie des données sur les serveurs', 'Can provide part of the data on servers')],
    ['RGESN', t('78 critères d’écoconception des services numériques.', '78 criteria for the eco-design of digital services.'), t('Toute équipe, si elle le souhaite.', 'Any team, if it wants to.'), 'half', `${t('En éclaire six.', 'Sheds light on six.')} ${rgesn}`],
  ];
  const duties = [
    ['BEGES', t('Le bilan carbone d’une organisation, publié avec un plan de transition.', 'The carbon footprint of an organisation, published with a transition plan. A French law.'), t('Obligatoire. Tous les 3 ans pour l’État, les principales collectivités et les organismes publics de plus de 250 personnes. Tous les 4 ans pour les entreprises de plus de 500 personnes.', 'Mandatory. Every 3 years for the State, the main local authorities and public bodies of more than 250 people. Every 4 years for companies of more than 500 people.'), 'half', t('Peut nourrir le plan de transition', 'Can feed the transition plan')],
    [t('Loi REEN, article 35', 'REEN law, article 35'), t('Une stratégie numérique responsable, avec un bilan chaque année.', 'A responsible digital strategy, reviewed every year. A French law.'), t('Obligatoire pour les communes et les intercommunalités de plus de 50 000 habitants.', 'Mandatory for municipalities and groups of municipalities of more than 50,000 inhabitants.'), 'half', t('Peut documenter une des mesures', 'Can document one of the measures')],
    ['CSRD, ESRS E1', t('Le rapport de durabilité européen. ESRS E1 en est le volet climat.', 'The European sustainability report. ESRS E1 is its climate part.'), t('Obligatoire pour les entreprises de plus de 1 000 salariés et de plus de 450 millions d’euros de chiffre d’affaires.', 'Mandatory for companies of more than 1,000 employees and more than 450 million euros in turnover.'), 'half', t('Fournit une petite partie des données', 'Provides a small part of the data')],
  ];
  const name = t('Texte', 'Text');

  const aligned = [
    t('<strong>La même formule</strong> : l’énergie, multipliée par le carbone de l’électricité, plus une part de la fabrication des serveurs. Le tout ramené à une requête.', '<strong>The same formula</strong>: energy, times the carbon of electricity, plus a share of making the servers. All of it brought down to one request.'),
    t('<strong>Une lecture partielle</strong> : nous avons lu en entier la version libre de la méthode, pas le texte de l’ISO, qui est payant.', '<strong>A partial reading</strong>: we read the free version of the method in full, not the ISO text, which is behind a paywall.'),
    t('<strong>Aucun contrôle extérieur</strong> : personne d’indépendant n’a encore vérifié que notre calcul respecte la norme.', '<strong>No outside check</strong>: nobody independent has verified yet that our calculation meets the standard.'),
    t(`<strong>Une énergie souvent estimée</strong> : sans sonde sur le serveur, elle est connue à un facteur 10 près. ${doc('ENERGY', 'ENERGY', 'Comprendre le calcul')}`, `<strong>Energy that is often estimated</strong>: without a probe on the server, it is known to within a factor of 10. ${doc('ENERGY', 'ENERGY', 'Understand the calculation')}`),
  ];
  const ademe = [
    t('<strong>Le même calcul pour les serveurs</strong> : l’énergie, l’efficacité du centre de données, le carbone de l’électricité, plus une part de la fabrication.', '<strong>The same calculation for servers</strong>: energy, the efficiency of the data centre, the carbon of electricity, plus a share of manufacturing.'),
    t('<strong>Un périmètre bien plus large</strong> : le référentiel compte aussi les terminaux, le réseau, les services tiers, la fin de vie du matériel, et d’autres impacts que le carbone.', '<strong>A much wider scope</strong>: the rules also count user devices, the network, third-party services, the end of life of the hardware, and impacts other than carbon.'),
    t('<strong>Un partage différent</strong> : il répartit l’énergie selon le travail du processeur, de la mémoire et du stockage. Sans sonde, nous la répartissons selon le nombre d’appels.', '<strong>A different split</strong>: they share energy by the work of the processor, memory and storage. Without a probe, we share it by the number of calls.'),
    t('<strong>Pas de comparaison entre applications</strong> : le référentiel ne permet pas de dire que l’une est meilleure que l’autre, et nos chiffres non plus.', '<strong>No comparison between applications</strong>: the rules cannot tell that one is better than another, and neither can our figures.'),
  ];
  const report = [
    t('<strong>N’ajoutez pas nos chiffres au total</strong> : l’électricité de vos serveurs y est en général déjà. Vous la compteriez deux fois.', '<strong>Do not add our figures to the total</strong>: the electricity of your servers is usually in it already. You would count it twice.'),
    t('<strong>Servez-vous-en pour les actions</strong> : quelle application corriger d’abord, et ce qui a changé après la correction.', '<strong>Use them for the actions</strong>: which application to fix first, and what changed after the fix.'),
    t('<strong>Citez toujours la fourchette</strong>, et dites qu’il s’agit d’une estimation.', '<strong>Always quote the range</strong>, and say it is an estimate.'),
    t(`<strong>Pour ESRS E1</strong>, chaque rapport dit où va chaque chiffre. C’est une aide, pas une certification. ${doc('REPORTING#correspondance-esrs-e1-v13', 'REPORTING#esrs-e1-crosswalk-v13', 'Voir la correspondance')} ${link('/fr/disclosure', 'Lire un rapport pas à pas')}`, `<strong>For ESRS E1</strong>, each report says where each figure goes. It is an aid, not a certification. ${doc('REPORTING#correspondance-esrs-e1-v13', 'REPORTING#esrs-e1-crosswalk-v13', 'See the mapping')} ${link('/disclosure', 'Read a report step by step')}`),
  ];
  const missing = [
    t('<strong>Mesurer plus souvent</strong> l’énergie, au lieu de l’estimer.', '<strong>Measure energy more often</strong>, instead of estimating it.'),
    t('<strong>Partager l’énergie</strong> comme le demande le référentiel de l’ADEME.', '<strong>Share energy</strong> the way the ADEME rules ask.'),
    t('<strong>Faire relire notre méthode</strong> par un tiers indépendant.', '<strong>Have our method reviewed</strong> by an independent third party.'),
    t('<strong>Réussir un premier essai</strong> dans un organisme public.', '<strong>Run a first successful trial</strong> in a public body.'),
  ];
  const sources = [
    t(`<strong>BEGES</strong> : ${link(BEGES, 'article L229-25 du code de l’environnement')}. Il liste les collectivités concernées, avec un seuil plus bas pour les entreprises d’outre-mer et une exception pour les collectivités qui ont un plan climat.`, `<strong>BEGES</strong>: ${link(BEGES, 'article L229-25 of the French environmental code')}. It lists the local authorities concerned, with a lower threshold for companies overseas and an exception for authorities with a climate plan.`),
    t(`<strong>Loi REEN</strong> : ${link(REEN, 'loi du 15 novembre 2021')}, lue dans sa version d’origine.`, `<strong>REEN law</strong>: ${link(REEN, 'law of 15 November 2021')}, read in its original version.`),
    t(`<strong>CSRD</strong> : ${link(CSRD, 'résumé officiel de la directive 2026/470')}, qui a relevé les seuils. Chaque pays doit encore l’appliquer dans son droit.`, `<strong>CSRD</strong>: ${link(CSRD, 'official summary of directive 2026/470')} (in French), which raised the thresholds. Each country still has to write it into its law.`),
    t(`<strong>Méthodes</strong> : ${link(SCI, 'SCI')} et ${link(GHG, 'GHG Protocol')}. Nos lectures sont dans ${link('/fr/sources#reference-frameworks', 'les sources')}.`, `<strong>Methods</strong>: ${link(SCI, 'SCI')} and ${link(GHG, 'GHG Protocol')}. What we read is in ${link('/sources#reference-frameworks', 'the sources')}.`),
    t(`<strong>ADEME</strong> : ${link(ADEME, 'référentiel des applicatifs numériques')}, lu en entier. Il renvoie à un référentiel parent, dont nous n’avons lu que la première version.`, `<strong>ADEME</strong>: ${link(ADEME, 'rules for digital applications')} (in French), read in full. They refer to parent rules, of which we only read the first version.`),
    t(`<strong>Une erreur, ou un texte oublié ?</strong> ${link(ISSUES, 'Signalez-le dans une issue')}`, `<strong>A mistake, or a missing text?</strong> ${link(ISSUES, 'Report it in an issue')}`),
  ];

  return intro(t('Normes et référentiels', 'Standards and frameworks'), [
    t('Quels textes comptent pour le carbone d’un logiciel, qui doit les appliquer, et ce que Perf Sentinel apporte pour chacun.', 'Which texts matter for the carbon of software, who has to apply them, and what Perf Sentinel brings to each.'),
    t('<strong>Perf Sentinel n’est pas encore un outil réglementaire.</strong> Il aide à agir et à documenter, il n’établit aucun bilan officiel.', '<strong>Perf Sentinel is not a regulatory tool yet.</strong> It helps you act and document, it does not produce any official report.')]) +
    contents(lang, [['texts', t('Les textes', 'The texts')], ['aligned', t('« Aligné sur le SCI »', '“Aligned with the SCI”')], ['ademe', t('Face au référentiel ADEME', 'Against the ADEME rules')], ['reports', t('Dans un bilan officiel', 'In an official report')], ['missing', t('Ce qui manque encore', 'What is still missing')], ['sources', t('Sources', 'Sources')]]) +
    section('texts', t('Les textes', 'The texts'), [t('La dernière colonne est notre lecture. Aucun des organismes cités ne l’a validée.', 'The last column is our reading. None of the bodies named has endorsed it.')],
      `<h3 class="sub">${t('Ce que la loi impose', 'What the law requires')}</h3>${verdictTable('duties-table', t('Les obligations légales', 'The legal duties'), name, heads, duties)}<h3 class="sub">${t('Les méthodes', 'The methods')}</h3>${verdictTable('methods-table', t('Les méthodes', 'The methods'), name, heads, methods)}`) +
    section('aligned', t('« Aligné sur le SCI »', '“Aligned with the SCI”'), [t('Nous l’écrivons souvent. Voici ce que cela veut dire, et ce que cela ne veut pas dire.', 'We often write it. Here is what it means, and what it does not.')], list(aligned, 'pts')) +
    section('ademe', t('Face au référentiel ADEME', 'Against the ADEME rules'), [t('Un rapport Perf Sentinel n’est pas une évaluation au sens de l’ADEME. Il peut en nourrir une partie.', 'A Perf Sentinel report is not an assessment in the ADEME sense. It can feed part of one.')], list(ademe, 'pts')) +
    section('reports', t('Dans un bilan officiel', 'In an official report'), [t('Un bilan couvre toute l’organisation : bâtiments, déplacements, achats. Perf Sentinel n’en voit que les logiciels suivis.', 'A footprint covers the whole organisation: buildings, travel, purchases. Perf Sentinel only sees the software it follows.')], list(report, 'pts')) +
    section('missing', t('Ce qui manque encore', 'What is still missing'), `<ol class="four">${missing.map((m) => `<li>${m}</li>`).join('')}</ol><p>${t(
      `C’est le chemin vers un usage réglementaire, sans date pour l’instant. Vous êtes concerné ? ${link(ISSUES, 'Parlons-en')}`, `This is the path to regulatory use, with no date for now. Does it concern you? ${link(ISSUES, 'Let us talk')}`)}</p>`) +
    section('sources', t('Sources', 'Sources'), [t('Textes relus en décembre 2026.', 'Texts read again in December 2026.')], list(sources, 'pts'));
}

const COPY = {
  en: { title: 'Standards and frameworks', desc: 'SCI, GHG Protocol, BEGES, CSRD, REEN law, RGESN: who has to apply them, what Perf Sentinel brings to each, and what it does not claim.' },
  fr: { title: 'Normes et référentiels', desc: 'SCI, GHG Protocol, BEGES, CSRD, loi REEN, RGESN : qui doit les appliquer, ce que Perf Sentinel apporte à chacun, et ce qu’il ne prétend pas.' },
};
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) writePages('standards', COPY, standardsMain, process.argv[2]);
