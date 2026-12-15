// Generate data.js from ../src/modul.rs, route definitions in
// ../src/modules/<modul>/, and Inertia pages in ../resources/js/pages/.
// Run: node build-data.mjs
import { readFileSync, writeFileSync, readdirSync, existsSync } from 'node:fs';
import { join, relative } from 'node:path';

const root = new URL('..', import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1');
const src = readFileSync(join(root, 'src/modul.rs'), 'utf8');

const pickList = (name) => {
    const m = src.match(new RegExp(`${name}[^=]*=\\s*&\\[([\\s\\S]*?)\\];`));
    return m ? [...m[1].matchAll(/"([^"]+)"/g)].map((x) => x[1]) : [];
};

function walk(dir, ext) {
    if (!existsSync(dir)) return [];
    const out = [];
    for (const e of readdirSync(dir, { withFileTypes: true })) {
        const p = join(dir, e.name);
        if (e.isDirectory()) out.push(...walk(p, ext));
        else if (!ext || e.name.endsWith(ext)) out.push(p);
    }
    return out;
}

// UI page folder -> backend module (by feature name; pages live under
// resources/js/pages/module/<feature>/).
const UI_MAP = [
    ['auth/', 'akses'],
    ['dashboard', 'akses'],
    ['profile', 'akses'],
    ['settings', 'akses'],
    ['notifications', 'akses'],
    ['errors/', 'akses'],
    ['module/akuntansi/', 'akuntansi'],
    ['module/apotek/', 'apotek'],
    ['module/depo/', 'apotek'],
    ['module/bridging-kunjungan/', 'bridging'],
    ['module/integrasi/', 'bridging'],
    ['module/sep/', 'bridging'],
    ['module/pembayaran/berkas-klaim/', 'bridging'],
    ['module/pembayaran/grouping/', 'bridging'],
    ['module/aset/', 'gudang'],
    ['module/gudang/', 'gudang'],
    ['module/master/gudang/', 'gudang'],
    ['module/pembelian/', 'gudang'],
    ['module/billing/', 'kasir'],
    ['module/kasir/', 'kasir'],
    ['module/pembayaran/tagihan/', 'kasir'],
    ['module/ambulance/', 'layanan_khusus'],
    ['module/bank-darah/', 'layanan_khusus'],
    ['module/cssd/', 'layanan_khusus'],
    ['module/forensik/', 'layanan_khusus'],
    ['module/hd/', 'layanan_khusus'],
    ['module/icu/', 'layanan_khusus'],
    ['module/jenazah/', 'layanan_khusus'],
    ['module/laundry/', 'layanan_khusus'],
    ['module/layanan-khusus/', 'layanan_khusus'],
    ['module/radioterapi/', 'layanan_khusus'],
    ['module/transplantasi/', 'layanan_khusus'],
    ['module/master/medis/', 'master'],
    ['module/master/umum/', 'master'],
    ['module/pasien/', 'pasien'],
    ['module/igd/', 'pelayanan'],
    ['module/keamanan/', 'pelayanan'],
    ['module/obstetri/', 'pelayanan'],
    ['module/pelayanan/', 'pelayanan'],
    ['module/visite/', 'pelayanan'],
    ['module/anjungan/', 'pendaftaran'],
    ['module/antrian/', 'pendaftaran'],
    ['module/monitor/', 'pendaftaran'],
    ['module/pendaftaran/', 'pendaftaran'],
    ['module/pendaftaran-online/', 'pendaftaran'],
    ['pengaturan/', 'pengaturan'],
    ['module/gizi/', 'penunjang'],
    ['module/pelayanan-penunjang/', 'penunjang'],
    ['module/prog/', 'program_kesehatan'],
    ['module/rawat-inap/', 'rawat_inap'],
    ['module/payroll/', 'sdm_payroll'],
    ['module/penelitian/', 'sdm_payroll'],
    ['module/residensi/', 'sdm_payroll'],
    ['module/sdm/', 'sdm_payroll'],
    ['module/laporan/', 'laporan'],
    ['module/sirs/', 'laporan'],
];
const uiByModule = {};
const pagesDir = join(root, 'resources/js/pages');
for (const f of walk(pagesDir, '.tsx')) {
    const rel = relative(pagesDir, f).split('\\').join('/');
    const hit = UI_MAP.filter(([pre]) => rel.startsWith(pre)).sort((a, b) => b[0].length - a[0].length)[0];
    if (hit) (uiByModule[hit[1]] ??= []).push(rel);
}

const modules = [];
const starts = [...src.matchAll(/Modul\s*\{/g)].map((m) => m.index);
for (let i = 0; i < starts.length; i++) {
    const body = src.slice(starts[i], starts[i + 1] ?? src.indexOf('];', starts[i]));
    const nama = body.match(/nama:\s*"([^"]+)"/)?.[1];
    if (!nama) continue;
    const proses = [...body.matchAll(/id:\s*"([^"]+)",\s*nama:\s*"([^"]+)"/g)].map((x) => ({ id: x[1], nama: x[2] }));
    const tabelBody = body.split(/proses:\s*&?\[/)[0];
    const tabel = [...tabelBody.matchAll(/"([^"]+)"/g)].map((x) => x[1]).filter((t) => t !== nama);

    const modDir = join(root, 'src/modules', nama);
    const files = walk(modDir, '.rs').map((f) => relative(modDir, f).split('\\').join('/'));
    const routes = [];
    for (const f of files) {
        const t = readFileSync(join(modDir, f), 'utf8');
        for (const mm of t.matchAll(/route\.(get|post|put|patch|delete)\("([^"]+)"/g)) {
            routes.push({ method: mm[1].toUpperCase(), path: mm[2] });
        }
    }
    const prefixSet = new Set();
    for (const f of files) {
        const t = readFileSync(join(modDir, f), 'utf8');
        for (const mm of t.matchAll(/\.prefix\("([^"]+)"/g)) prefixSet.add(mm[1]);
    }
    const prefixes = prefixSet.size
        ? [...prefixSet]
        : [
              ...new Set(
                  routes
                      .map((r) => r.path.split('/').filter(Boolean)[0])
                      .filter(Boolean)
                      .map((s) => '/' + s),
              ),
          ];
    const internal = [
        'handlers.rs',
        'actions.rs',
        'domain.rs',
        'events.rs',
        'seeder.rs',
        'models/',
        'handlers_domain.rs',
    ].filter((k) => files.some((f) => f === k || f.startsWith(k)));

    modules.push({
        nama,
        tabel,
        proses,
        routes: routes.length,
        prefixes: prefixes.slice(0, 5),
        routePaths: routes.map((r) => `${r.method} ${r.path}`),
        internal,
        files: files.length,
        ui: (uiByModule[nama] ?? []).sort(),
    });
}

const data = { framework: pickList('TABEL_FRAMEWORK'), modules };
writeFileSync(
    join(root, 'diagram-web/data.js'),
    `// Generated by build-data.mjs — do not edit by hand.\nwindow.DIAGRAM_DATA = ${JSON.stringify(data, null, 2)};\n`,
);
for (const m of modules) {
    console.log(
        `${m.nama.padEnd(20)} ${m.proses.length}p ${m.tabel.length}t rute=${m.routes} ui=${m.ui.length} [${m.prefixes.join(' ')}]`,
    );
}
console.log(
    `TOTAL proses=${modules.reduce((a, m) => a + m.proses.length, 0)} tabel=${modules.reduce((a, m) => a + m.tabel.length, 0)} rute=${modules.reduce((a, m) => a + m.routes, 0)} ui=${modules.reduce((a, m) => a + m.ui.length, 0)}`,
);
