'use strict';
const D = window.DIAGRAM_DATA;
const $ = (s) => document.querySelector(s);
const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
const modules = D.modules;
const byName = (n) => modules.find((m) => m.nama === n);
const trunc = (s, n) => (s.length > n ? s.slice(0, n - 1) + '…' : s);

// Top-down tree ala GitDiagram: root → platform → service groups → modules
// → submodule pills. Layout computed per group so nothing overlaps.
const GROUPS = [
    {
        id: 'access',
        label: 'ACCESS AND PLATFORM',
        stroke: '#4a6fb5',
        text: '#7aa5e8',
        bg: '#1a2236',
        cols: 2,
        pseudoRow: ['frontend', 'routing', 'kernelnode'],
        modules: ['akses', 'pengaturan'],
    },
    {
        id: 'clinical',
        label: 'CLINICAL SERVICES',
        stroke: '#2f7a5c',
        text: '#4ade9e',
        bg: '#14241d',
        cols: 2,
        modules: ['pelayanan', 'penunjang', 'rawat_inap', 'layanan_khusus'],
    },
    {
        id: 'hospital',
        label: 'HOSPITAL OPERATIONS',
        stroke: '#8a4a56',
        text: '#f08a9b',
        bg: '#26181d',
        cols: 2,
        modules: ['gudang', 'akuntansi', 'kasir', 'laporan', 'sdm_payroll', 'master', 'apotek', 'program_kesehatan'],
    },
    {
        id: 'external',
        label: 'EXTERNAL INTEGRATION',
        stroke: '#5a4a8a',
        text: '#a78bfa',
        bg: '#1c162e',
        cols: 1,
        modules: ['bridging'],
        extraPill: 'healthservices',
    },
    {
        id: 'patient',
        label: 'PATIENT ENCOUNTERS',
        stroke: '#8a6d34',
        text: '#e8b45a',
        bg: '#241c10',
        cols: 3,
        modules: ['pasien', 'pendaftaran'],
        extraPill: 'queue',
    },
];
const PSEUDO = {
    frontend: ['React screens', 'pages/', '#38bdf8'],
    routing: ['Web routing', 'web.rs', '#38bdf8'],
    kernelnode: ['Kernel contracts', 'kernel/mod.rs', '#a78bfa'],
    queue: ['Queue and check-in', 'monitor.rs', '#e8b45a'],
    healthservices: ['Health services', 'BPJS · Satu Sehat', '#a78bfa'],
};
const MOD_TITLES = {
    akses: 'Accounts and access',
    pengaturan: 'Facility settings',
    master: 'Clinical master data',
    pasien: 'Patient records',
    pendaftaran: 'Patient registration',
    pelayanan: 'Clinical care',
    penunjang: 'Lab and imaging',
    rawat_inap: 'Inpatient care',
    layanan_khusus: 'Specialty services',
    gudang: 'Inventory',
    akuntansi: 'Accounting',
    kasir: 'Billing and cashier',
    laporan: 'Reports',
    sdm_payroll: 'Staff and payroll',
    apotek: 'Pharmacy',
    program_kesehatan: 'Public health',
    bridging: 'Health integrations',
};
const INFO = {
    akses: ['Fondasi', 'Akun, posker → peran → izin (RBAC), login/throttle, CSRF, kontrak Inertia, kunci API gudang.'],
    pengaturan: [
        'Fondasi',
        'Identitas fasilitas, toggle layanan luar, kredensial BPJS/Satu Sehat, gudang utama, logo.',
    ],
    master: ['Fondasi', 'Data induk: asuransi+bank, poli, ICD, tarif, wilayah, alergi, diet, tindakan, GCS.'],
    pasien: ['Layanan pasien', 'Registrasi nomor RM, verifikasi, riwayat, wilayah berantai, TTD persetujuan.'],
    sdm_payroll: ['SDM', 'Pegawai, dokter/perawat + lisensi, jadwal, payroll & PPh 21, residensi, penelitian.'],
    gudang: [
        'Logistik & keuangan',
        'Master barang & harga, pembelian, stok FEFO/BHP, opname, aset, permintaan antar klinik.',
    ],
    akuntansi: ['Logistik & keuangan', 'Jurnal umum seimbang dengan bagan akun (COA).'],
    pendaftaran: [
        'Layanan pasien',
        'Kunjungan & antrean: loket, monitor, anjungan, online, finalisasi gerbang keselamatan.',
    ],
    rawat_inap: ['Klinis', 'Admisi, tempat tidur, mutasi kamar, tarif kamar, rekonsiliasi obat tiga titik.'],
    pelayanan: [
        'Klinis',
        'Status kunjungan, SO, SOAP dokter/bidan, CPPT, triase, bedah, obstetri, surat, rujukan, visite, audit.',
    ],
    penunjang: ['Klinis', 'Lab (order–status–hasil–parameter), radiologi, gizi.'],
    apotek: ['Farmasi & layanan', 'Resep, gerbang keselamatan 8 aturan, faktur FEFO, stok per batch, depo.'],
    layanan_khusus: [
        'Farmasi & layanan',
        'ICU/HD, CSSD, bank darah, jenazah, ambulans, laundry, radioterapi, visum, transplantasi.',
    ],
    program_kesehatan: ['Farmasi & layanan', 'KIA, KB, imunisasi, kesling, surveilans KLB, SPM, PIS-PK.'],
    kasir: [
        'Logistik & keuangan',
        'Faktur & bayar, tagihan kunjungan final, billing gabungan, piutang, deposit, VA, tutup kas.',
    ],
    bridging: ['Integrasi & laporan', 'SEP/VClaim BPJS (HMAC), PCare, Satu Sehat, Kemenkes, INA-CBG, klaim JKN.'],
    laporan: ['Integrasi & laporan', 'SIRS RL1–RL5, indikator hunian BOR/ALOS/TOI/BTO, katalog RL & ICD-10.'],
};
const SIDE_INFO = {
    pengguna: [
        'Hospital staff',
        'Pengguna klinik: dokter, perawat, bidan, kasir, admin. Izin per aksi dari rantai akun → posker → peran → izin (modul akses).',
    ],
    frontend: [
        'React screens',
        'Inertia v3 + React + TS + Tailwind di resources/js/pages/ (151 halaman terpetakan ke modulnya). Prop bersama: auth, fasilitas, web_setting, flash; kredensial BPJS tidak dibagikan ke browser (R-02).',
    ],
    routing: [
        'Web routing',
        'src/routes/web.rs merangkai routes() tiap modul + alias /up. Rute /api/* bersesi cookie dijaga CSRF (R-03); izin dijaga can() dan modul aktif pastikan_modul().',
    ],
    kernelnode: [
        'Kernel contracts',
        'src/kernel/ Rust murni: kontrak lintas modul, rantai izin, HasilProses, waktu Asia/Jakarta, stempel audit. src/adaptor/ jembatan tipis ke framework.',
    ],
    queue: [
        'Queue and check-in',
        'Bagian modul pendaftaran: monitor antrean — loket tampilan, papan per kategori, panggil/panggil ulang; anjungan mandiri & pendaftaran online.',
    ],
    healthservices: [
        'Health services',
        'Layanan luar yang disambung modul bridging: BPJS VClaim/PCare, Satu Sehat, Kemenkes, INA-CBG.',
    ],
    kernel: [
        'kernel/',
        'Rust murni tanpa framework: kontrak lintas modul (PenyediaPosker, PenyediaModul, KunciAtomik), rantai izin, HasilProses, waktu Asia/Jakarta (jiff), stempel audit. Dijaga tes batas_framework.',
    ],
    adaptor: [
        'adaptor/',
        'Penghubung tipis kernel ↔ framework laravel-rust: jam adaptor/waktu.rs dan implementasi kontrak kunci adaptor/kunci.rs.',
    ],
    mariadb: [
        'MariaDB',
        'Database tunggal. Tiap tabel hanya boleh diubah modul pemiliknya. 269 tabel modul + 6 framework (' +
            D.framework.join(', ') +
            ').',
    ],
    redis: [
        'Redis',
        'Cache data jarang berubah (izin pengguna sekali per permintaan), kunci atomik nomor dokumen/antrean, throttle login.',
    ],
    eksternal: [
        'Layanan luar',
        'Disambung hanya modul bridging: BPJS VClaim/PCare, Satu Sehat, Kemenkes, INA-CBG. Kredensial hanya di server (R-02); tiap panggilan dicatat bridging_logs. Aliran balik antar-modul lewat event: AntrianPelayananDiperbarui & RujukanPelayananDikirim (pelayanan → bridging), PasienDidaftarkan, PendaftaranDibatalkan.',
    ],
};

// Labelled flows like the reference screenshot (module/pseudo ids).
const EDGES = [
    ['pengguna', 'frontend', 'uses'],
    ['frontend', 'routing', 'submits requests'],
    ['routing', 'akses', 'routes access'],
    ['routing', 'pelayanan', 'routes to'],
    ['routing', 'gudang', 'routes to'],
    ['routing', 'bridging', 'routes to'],
    ['routing', 'pendaftaran', 'routes to'],
    ['akses', 'kernelnode', 'depends on'],
    ['pelayanan', 'penunjang', 'requests services'],
    ['pelayanan', 'rawat_inap', 'coordinates care'],
    ['pelayanan', 'layanan_khusus', 'serves specialty care'],
    ['pelayanan', 'pendaftaran', 'reads visits'],
    ['pendaftaran', 'pasien', 'registers patients'],
    ['pendaftaran', 'queue', 'serves queue'],
    ['akuntansi', 'sdm_payroll', 'reads clinicians'],
    ['gudang', 'master', 'manages item data'],
    ['kasir', 'master', 'loads payment data'],
    ['laporan', 'apotek', 'reads pharmacy data'],
    ['apotek', 'pendaftaran', 'reads visits'],
    ['kasir', 'pasien', 'reads patients'],
    ['bridging', 'healthservices', 'synchronizes records'],
    ['bridging', 'pendaftaran', 'loads visit data'],
];
// Cross-module submodule → submodule flows (real process dependencies).
const SUB_EDGES = [
    ['master_data_umum', 'pasien_registrasi', 'data umum'],
    ['master_poli', 'pendaftaran_simpan', 'poli'],
    ['master_asuransi', 'pendaftaran_simpan', 'penjamin'],
    ['master_data_medis', 'pelayanan_soap_dokter', 'ICD & tindakan'],
    ['master_data_medis', 'penunjang_lab_order', 'group lab'],
    ['master_data_medis', 'kasir_tagihan', 'tarif'],
    ['master_data_medis', 'apotek_resep', 'instruksi obat'],
    ['pasien_registrasi', 'pendaftaran_simpan', 'pasien terdaftar'],
    ['pendaftaran_simpan', 'pelayanan_status', 'kunjungan'],
    ['pendaftaran_simpan', 'bridging_sep', 'terbit SEP'],
    ['pendaftaran_finalisasi', 'kasir_tagihan', 'tagihan final'],
    ['pelayanan_soap_dokter', 'penunjang_lab_order', 'order lab'],
    ['pelayanan_soap_dokter', 'apotek_resep', 'resep'],
    ['pelayanan_permintaan', 'penunjang_radiologi_order', 'order radiologi'],
    ['pelayanan_dasbor', 'bridging_kunjungan', 'event antrean PCare'],
    ['pelayanan_rujukan', 'bridging_vclaim', 'rujukan PCare'],
    ['apotek_faktur_prabayar', 'kasir_bayar', 'faktur dibayar'],
    ['gudang_master_barang', 'apotek_stok', 'batch gudang'],
    ['sdm_dokter_jadwal', 'pendaftaran_papan', 'jadwal dokter'],
    ['sdm_pegawai', 'akses_izin_pengguna', 'posker pegawai'],
    ['pengaturan_kredensial', 'bridging_sep', 'kredensial BPJS'],
    ['pengaturan_gudang_utama', 'gudang_api_utama', 'gudang utama aktif'],
    ['akses_kunci_api_gudang', 'gudang_api_utama', 'kunci API'],
    ['kasir_tagihan', 'bridging_inacbg', 'grouping INA-CBG'],
    ['rawat_inap_admisi', 'kasir_billing', 'billing gabungan'],
    ['master_data_umum', 'sdm_pegawai', 'data pegawai'],
    ['master_data_medis', 'pelayanan_soap_bidan', 'ICD bidan'],
    ['pasien_verifikasi', 'pendaftaran_simpan', 'status verifikasi'],
    ['pendaftaran_papan', 'pelayanan_status', 'tandai hadir'],
    ['sdm_dokter_data', 'pelayanan_soap_dokter', 'dokter pemeriksa'],
    ['sdm_perawat', 'pelayanan_so_perawat', 'perawat'],
    ['rawat_inap_tempat_tidur', 'pelayanan_visite', 'visite inap'],
    ['program_kesehatan_kia', 'pelayanan_soap_bidan', 'poli KIA'],
    ['kasir_tutup', 'akuntansi_jurnal', 'jurnal tutup kas'],
];
const MASTER_RELS = [
    ['pasien', 'wilayah & data umum pasien'],
    ['pendaftaran', 'poli, penjamin, tarif administrasi'],
    ['pelayanan', 'ICD, tindakan, alergi, diet, GCS, HTT, obat'],
    ['penunjang', 'group lab & master radiologi'],
    ['apotek', 'instruksi obat, tarif farmasi, depo'],
    ['rawat_inap', 'tarif ruangan'],
    ['kasir', 'tarif tindakan/admin, PPN'],
    ['sdm_payroll', 'spesialis & pendidikan'],
];

// Geometry
const W = 1920,
    COLW = 330,
    PILW = 260,
    PILH = 54,
    SUBW = 152,
    SUBH = 32,
    SUBGAP = 22,
    SUBV = 18;
const clusterH = (m) => PILH + 12 + Math.ceil(m.proses.length / 2) * (SUBH + SUBV);
function groupSize(g) {
    const w = g.cols * COLW + (g.cols - 1) * 16 + 32;
    let h = 48;
    if (g.pseudoRow) h += PILH + 16;
    const rows = [];
    for (let i = 0; i < g.modules.length; i += g.cols) {
        rows.push(Math.max(...g.modules.slice(i, i + g.cols).map((n) => clusterH(byName(n)))));
    }
    if (g.extraPill && g.id === 'external') h += clusterH(byName('bridging')) + 16 + PILH;
    else h += rows.reduce((a, b) => a + b, 0) + (rows.length - 1) * 20;
    if (g.extraPill && g.id === 'patient') h = Math.max(h, 48 + (g.pseudoRow ? PILH + 16 : 0) + Math.max(...rows) + 24);
    return { w, h: h + 22 };
}
function layout() {
    const sizes = Object.fromEntries(GROUPS.map((g) => [g.id, groupSize(g)]));
    const pos = {};
    pos.access = { x: (W - sizes.access.w) / 2, y: 120 };
    const row2Y = 120 + sizes.access.h + 96;
    pos.clinical = { x: 40, y: row2Y };
    pos.hospital = { x: W - sizes.hospital.w - 40, y: row2Y };
    pos.external = { x: 40, y: row2Y + sizes.clinical.h + 48 };
    pos.patient = {
        x: (W - sizes.patient.w) / 2,
        y: Math.max(pos.hospital.y + sizes.hospital.h, pos.external.y + sizes.external.h) + 64,
    };
    return { pos, sizes, bottom: pos.patient.y + sizes.patient.h };
}

function render() {
    const { pos, sizes, bottom } = layout();
    const H = bottom + 230;
    const pill = {}; // id -> {x,y,w,h,cx,cy} for module & pseudo pills
    const subRect = {}; // process id -> rect of its submodule pill
    const clusterAt = (mod, x, y) => {
        pill[mod] = { x: x + (COLW - PILW) / 2, y, w: PILW, h: PILH };
        byName(mod).proses.forEach((pr, i) => {
            const sx = x + (i % 2) * (SUBW + SUBGAP);
            const sy = y + PILH + 12 + Math.floor(i / 2) * (SUBH + SUBV);
            subRect[pr.id] = { x: sx, y: sy, w: SUBW, h: SUBH, cx: sx + SUBW / 2, cy: sy + SUBH / 2 };
        });
    };

    let out = `<defs><marker id="arr" viewBox="0 0 8 7" markerWidth="8" markerHeight="7" markerUnits="userSpaceOnUse" refX="7" refY="3.5" orient="auto"><path d="M0,0 L8,3.5 L0,7" fill="#8f88a8"/></marker></defs><g id="viewport">`;

    // Pass 1: group boxes + compute pill positions
    const groupDraw = [];
    for (const g of GROUPS) {
        const { x, y } = pos[g.id],
            sz = sizes[g.id];
        groupDraw.push(`<rect class="groupbox" x="${x}" y="${y}" width="${sz.w}" height="${sz.h}" rx="16" fill="${g.bg}" stroke="${g.stroke}"/>
      <text class="grouplabel" x="${x + 18}" y="${y + 28}" fill="${g.text}">${g.label}</text>`);
        let cy = y + 44;
        if (g.pseudoRow) {
            const rowW = g.pseudoRow.length * 200 + (g.pseudoRow.length - 1) * 12;
            let px = x + (sz.w - rowW) / 2;
            for (const pid of g.pseudoRow) {
                pill[pid] = { x: px, y: cy, w: 200, h: PILH };
                px += 212;
            }
            cy += PILH + 16;
        }
        g.modules.forEach((mod, i) => {
            const col = i % g.cols,
                row = Math.floor(i / g.cols);
            // compute row offset from cluster heights of previous rows
            let offY = cy;
            for (let r = 0; r < row; r++) {
                offY += Math.max(...g.modules.slice(r * g.cols, (r + 1) * g.cols).map((n) => clusterH(byName(n)))) + 20;
            }
            clusterAt(mod, x + 16 + col * (COLW + 16), offY);
        });
        if (g.extraPill) {
            if (g.id === 'external') {
                pill[g.extraPill] = {
                    x: x + 16 + (COLW - 220) / 2,
                    y: cy + clusterH(byName('bridging')) + 16,
                    w: 220,
                    h: PILH,
                };
            } else {
                pill[g.extraPill] = { x: x + 16 + 2 * (COLW + 16), y: cy, w: COLW, h: PILH };
            }
        }
    }
    const cx = (id) => (id === 'pengguna' ? W / 2 : pill[id].x + pill[id].w / 2);
    const topOf = (id) => (id === 'pengguna' ? 88 : pill[id].y);
    const botOf = (id) => (id === 'pengguna' ? 88 : pill[id].y + pill[id].h);

    // Pass 2: edges (over group fills, under pills)
    for (const [f, t, label] of EDGES) {
        const sx = cx(f),
            sy = botOf(f),
            tx = cx(t),
            ty = topOf(t);
        const midY = sy + (ty - sy) / 2;
        out += `<path class="edge" data-from="${f}" data-to="${t}" d="M${sx},${sy} V${midY} H${tx} V${ty}" marker-end="url(#arr)"/>`;
        out += `<text class="elabel" x="${(sx + tx) / 2}" y="${midY - 5}" text-anchor="middle">${esc(label)}</text>`;
    }
    // Pass 3: group boxes
    out += groupDraw.join('');

    // Cross-module submodule edges + master bus: above group fills, below pills
    const subLabels = [];
    {
        const modOf = (pid) => modules.find((m) => m.proses.some((p) => p.id === pid))?.nama || pid;
        for (const [f, t, label] of SUB_EDGES) {
            const A = subRect[f],
                B = subRect[t];
            if (!A || !B) continue;
            const midX = (A.cx + B.cx) / 2;
            out += `<path class="edge sublink" data-from="${modOf(f)}" data-to="${modOf(t)}" d="M${A.x + SUBW},${A.cy} H${midX} V${B.cy} H${B.x}" marker-end="url(#arr)"/>`;
            subLabels.push(
                `<text class="elabel" x="${(A.x + SUBW + midX) / 2}" y="${A.cy - 5}" text-anchor="middle">${esc(label)}</text>`,
            );
        }
        const busY = bottom + 44;
        const mx = cx('master'),
            my = botOf('master');
        out += `<path class="edge bus" data-from="master" data-to="bus" d="M${mx},${my} V${busY}"/>`;
        out += `<path class="edge bus" data-from="master" data-to="bus" d="M${mx},${busY} H${cx('pasien')}"/>`;
        MASTER_RELS.forEach(([mod]) => {
            out += `<path class="edge bus" data-from="master" data-to="${mod}" d="M${cx(mod)},${busY} V${botOf(mod)}" marker-end="url(#arr)"/>`;
        });
    }

    // Root circle
    out += `<g class="node circle" data-id="pengguna"><circle cx="${W / 2}" cy="58" r="30"/>
    <text x="${W / 2}" y="55" text-anchor="middle">Hospital</text>
    <text x="${W / 2}" y="71" text-anchor="middle">staff</text></g>`;

    // Pass 4: pills + submodule pills
    const badgeOf = Object.fromEntries(MASTER_RELS.map(([m], i) => [m, i + 1]));
    for (const g of GROUPS) {
        for (const mod of g.modules) {
            const m = byName(mod),
                p = pill[mod];
            const badge = badgeOf[mod]
                ? `<circle class="seq" cx="${p.w - 2}" cy="2" r="10" fill="#38bdf8"/><text class="busrn" x="${p.w - 2}" y="5" text-anchor="middle">${badgeOf[mod]}</text>`
                : '';
            const masterBadge =
                mod === 'master'
                    ? `<circle class="seq" cx="${p.w - 2}" cy="2" r="10" fill="#38bdf8"/><text class="busrn" x="${p.w - 2}" y="5" text-anchor="middle">8</text>`
                    : '';
            out += `<g class="node" data-id="${mod}" transform="translate(${p.x},${p.y})">
        <rect width="${p.w}" height="${p.h}" rx="10" fill="${g.bg}" stroke="${g.stroke}"/>
        <text class="ntitle" x="12" y="22">${esc(MOD_TITLES[mod] || mod)}</text>
        <text class="nsub" x="12" y="39">${esc(mod)} · ${m.proses.length}p · ${m.tabel.length}t</text>${badge}${masterBadge}</g>`;
            // chain: module pill → each submodule pill → next, one by one (snake)
            {
                const clX = p.x - (COLW - PILW) / 2;
                const pillRect = (i) => {
                    const x = clX + (i % 2) * (SUBW + SUBGAP);
                    const yy = p.y + PILH + 12 + Math.floor(i / 2) * (SUBH + SUBV);
                    return { x, y: yy, cx: x + SUBW / 2, cy: yy + SUBH / 2 };
                };
                const first = pillRect(0);
                out += `<path class="edge subline" data-from="${mod}" data-to="${mod}" d="M${p.x + p.w / 2},${p.y + p.h} V${p.y + p.h + 6} H${first.cx} V${first.y}" marker-end="url(#arr)"/>`;
                for (let i = 0; i + 1 < m.proses.length; i++) {
                    const a = pillRect(i),
                        b = pillRect(i + 1);
                    if (i % 2 === 0) {
                        out += `<path class="edge subline" data-from="${mod}" data-to="${mod}" d="M${a.x + SUBW},${a.cy} H${b.x}" marker-end="url(#arr)"/>`;
                    } else {
                        const midY = a.y + SUBH + SUBV / 2;
                        out += `<path class="edge subline" data-from="${mod}" data-to="${mod}" d="M${a.cx},${a.y + SUBH} V${midY} H${b.cx} V${b.y}" marker-end="url(#arr)"/>`;
                    }
                }
            }
            // submodule pills
            m.proses.forEach((pr, i) => {
                const sx = p.x - (COLW - PILW) / 2 + (i % 2) * (SUBW + SUBGAP);
                const sy = p.y + PILH + 12 + Math.floor(i / 2) * (SUBH + SUBV);
                out += `<g class="node subpill" data-id="${mod}" transform="translate(${sx},${sy})">
          <title>${esc(pr.id)} — ${esc(pr.nama)}</title>
          <rect width="${SUBW}" height="${SUBH}" rx="8" fill="#171226" stroke="#332b47"/>
          <text class="ncell" x="8" y="20">${esc(trunc(pr.id, 26))}</text></g>`;
            });
        }
        const extras = [g.pseudoRow || [], g.extraPill ? [g.extraPill] : []].flat();
        for (const pid of extras) {
            const [t, sub, color] = PSEUDO[pid],
                p = pill[pid];
            out += `<g class="node" data-id="${pid}" transform="translate(${p.x},${p.y})">
        <rect width="${p.w}" height="${p.h}" rx="10" fill="${g.bg}" stroke="${color}"/>
        <text class="ntitle" x="12" y="22">${esc(t)}</text>
        <text class="nsub" x="12" y="39">${esc(sub)}</text></g>`;
        }
    }

    // Sublink labels on top layer (lines themselves sit under pills, see below)
    out += subLabels.join('');

    // Shared infrastructure strip
    const stripY = bottom + 96;
    const strip = [
        ['kernel', 'kernel/', 'kontrak · izin · waktu · audit (Rust murni)'],
        ['adaptor', 'adaptor/', 'jembatan tipis ke framework'],
        [
            'mariadb',
            'MariaDB',
            `${modules.reduce((a, m) => a + m.tabel.length, 0)} tabel modul + ${D.framework.length} framework`,
        ],
        ['redis', 'Redis', 'cache · kunci atomik · throttle'],
        ['eksternal', 'Layanan luar (via bridging)', 'BPJS · Satu Sehat · Kemenkes · INA-CBG'],
    ];
    const sw = (W - 16 - 4 * 12) / 5;
    out += `<text class="striplabel" x="8" y="${stripY - 10}">INFRASTRUKTUR BERSAMA — dipakai semua grup, bukan bagian pohon</text>`;
    strip.forEach(([id, t, sub], i) => {
        out += `<g class="node strip" data-id="${id}" transform="translate(${8 + i * (sw + 12)},${stripY})">
      <rect width="${sw}" height="62" rx="10"/>
      <text class="ntitle" x="12" y="26">${esc(t)}</text>
      <text class="nsub" x="12" y="46">${esc(trunc(sub, 44))}</text></g>`;
    });
    out += `</g>`;
    const svg = $('#diagram');
    svg.setAttribute('viewBox', `0 0 ${W} ${H}`);
    svg.setAttribute('preserveAspectRatio', 'xMidYMin slice');
    svg.innerHTML = out;
    resetPan();
}

// --- Pan & zoom ---
let pan = { k: 1, x: 0, y: 0 };
const svgEl = $('#diagram');
const curH = () => svgEl.viewBox.baseVal.height;
function applyPan() {
    const vp = $('#viewport');
    if (vp) vp.setAttribute('transform', `translate(${pan.x},${pan.y}) scale(${pan.k})`);
}
function resetPan() {
    pan = { k: 1, x: 0, y: 0 };
    applyPan();
}
function zoomAt(factor, cxv, cyv) {
    const r = svgEl.getBoundingClientRect();
    const sf = Math.max(r.width / W, r.height / curH());
    const offX = (W - r.width / sf) / 2;
    const px = offX + ((cxv ?? r.left + r.width / 2) - r.left) / sf;
    const py = ((cyv ?? r.top + r.height / 2) - r.top) / sf;
    const k2 = Math.min(6, Math.max(0.3, pan.k * factor));
    const f = k2 / pan.k;
    pan.x = px - (px - pan.x) * f;
    pan.y = py - (py - pan.y) * f;
    pan.k = k2;
    applyPan();
}
$('#zoom-in').onclick = () => zoomAt(1.25);
$('#zoom-out').onclick = () => zoomAt(0.8);
$('#zoom-reset').onclick = resetPan;

let drag = null,
    moved = false,
    downNode = null;
svgEl.addEventListener('pointerdown', (e) => {
    drag = { x: e.clientX, y: e.clientY, ox: e.clientX, oy: e.clientY };
    moved = false;
    downNode = e.target.closest('.node');
    svgEl.setPointerCapture(e.pointerId);
});
svgEl.addEventListener('pointermove', (e) => {
    if (!drag) return;
    if (!moved && Math.hypot(e.clientX - drag.ox, e.clientY - drag.oy) > 6) {
        moved = true;
        svgEl.classList.add('dragging');
    }
    if (moved) {
        const dx = e.clientX - drag.x,
            dy = e.clientY - drag.y;
        const r = svgEl.getBoundingClientRect();
        const sf = Math.max(r.width / W, r.height / curH());
        pan.x += dx / sf;
        pan.y += dy / sf;
        drag.x = e.clientX;
        drag.y = e.clientY;
        applyPan();
    }
});
svgEl.addEventListener('pointerup', (e) => {
    svgEl.classList.remove('dragging');
    const node = downNode || e.target.closest('.node');
    downNode = null;
    if (!moved && node) select(node.dataset.id);
    drag = null;
});
svgEl.addEventListener(
    'wheel',
    (e) => {
        e.preventDefault();
        zoomAt(e.deltaY < 0 ? 1.12 : 0.89, e.clientX, e.clientY);
    },
    { passive: false },
);
svgEl.addEventListener('mouseover', (e) => {
    const n = e.target.closest('.node');
    if (!n) return;
    document
        .querySelectorAll('.edge')
        .forEach((p) => p.classList.toggle('active', p.dataset.from === n.dataset.id || p.dataset.to === n.dataset.id));
});
svgEl.addEventListener('mouseleave', () =>
    document.querySelectorAll('.edge.active').forEach((p) => p.classList.remove('active')),
);

// --- Panel detail ---
function select(id) {
    document.querySelectorAll('.node.selected').forEach((n) => n.classList.remove('selected'));
    document.querySelectorAll(`.node[data-id="${CSS.escape(id)}"]`).forEach((n) => n.classList.add('selected'));
    showTab('detail');
    const panel = $('#panel-detail');
    const m = byName(id);
    if (!m) {
        const [t, d] = SIDE_INFO[id] ?? [id, ''];
        panel.innerHTML = `<h2>${esc(t)}</h2><p>${esc(d)}</p>`;
        return;
    }
    const [group, desc] = INFO[m.nama];
    const g = GROUPS.find((x) => x.modules.includes(m.nama));
    const depIdx = modules.indexOf(m);
    const navBtn = (j, label) =>
        modules[j] ? `<button type="button" data-goto="${modules[j].nama}">${label}: ${modules[j].nama}</button>` : '';
    panel.innerHTML = `
    <h2><span class="dot" style="background:${g ? g.stroke : '#38bdf8'}"></span>${esc(m.nama)}</h2>
    <p class="muted">${esc(group)} · ${g ? esc(g.label) : ''} · urutan dependensi #${depIdx + 1} · <code>src/modules/${esc(m.nama)}/</code></p>
    <p>${esc(desc)}</p>
    <div class="stats">
      <div class="stat"><b>${m.proses.length}</b><span>submodul</span></div>
      <div class="stat"><b>${m.tabel.length}</b><span>tabel</span></div>
      <div class="stat"><b>${m.routes}</b><span>rute</span></div>
      <div class="stat"><b>${m.ui.length}</b><span>halaman UI</span></div>
    </div>
    <div class="row">${navBtn(depIdx - 1, '← Lebih dasar')}${navBtn(depIdx + 1, 'Lebih lanjut →')}</div>
    <h3>UI — halaman Inertia (${m.ui.length})</h3>
    ${m.ui.length ? m.ui.map((u) => `<div class="proc"><code>${esc(u)}</code></div>`).join('') : `<p class="muted">Tidak ada halaman UI khusus (API/JSON).</p>`}
    <h3>Routing — prefix (${m.prefixes.length}) · ${m.routes} rute</h3>
    <div class="chips">${m.prefixes.map((p) => `<span class="chip">${esc(p)}</span>`).join('') || `<span class="muted">—</span>`}</div>
    <h3>Eksekusi — berkas kunci (${m.files} berkas .rs)</h3>
    <div class="chips">${m.internal.map((f) => `<span class="chip">${esc(f)}</span>`).join('')}</div>
    <h3>Semua submodul / proses (${m.proses.length})</h3>
    ${m.proses.map((p) => `<div class="proc"><code>${esc(p.id)}</code><small>${esc(p.nama)}</small></div>`).join('')}
    <h3>Tabel milik modul (${m.tabel.length})</h3>
    <div class="chips">${m.tabel.map((t) => `<span class="chip">${esc(t)}</span>`).join('')}</div>`;
    panel.querySelectorAll('[data-goto]').forEach((b) => (b.onclick = () => select(b.dataset.goto)));
}

function overview() {
    $('#panel-detail').innerHTML = `
    <h2>Alur Pengguna</h2>
    <p class="muted">Pohon top-down: <b>staf → React screens → web routing → akses</b>,
    bercabang ke <b>Clinical Services</b>, <b>Hospital Operations</b>, dan
    <b>Patient Encounters</b>; <b>External Integration</b> di kiri. Tiap modul
    dijabarkan submodulnya sebagai pill kecil di bawahnya, terhubung berantai
    per submodul — termasuk garis biru <b>lintas modul antar-submodul</b>
    (mis. master_data_medis → pelayanan_soap_dokter, pendaftaran_simpan → bridging_sep).</p>
    <p class="muted">Jalur master (bus bawah, badge biru): master dipakai pasien,
    pendaftaran, pelayanan, penunjang, apotek, rawat inap, kasir, dan SDM —
    nomor pada pill tujuan cocok urutan daftar ini.</p>
    <ol class="modlist">
      ${MASTER_RELS.map(([m, l], i) => `<li><button type="button" data-goto="${m}"><span>${i + 1}. master → ${m}</span><span class="muted">${l}</span></button></li>`).join('')}
    </ol>
    <p>Klik modul/submodul mana pun untuk detailnya: UI, rute, eksekusi, tabel.</p>`;
    document.querySelectorAll('[data-goto]').forEach((b) => (b.onclick = () => select(b.dataset.goto)));
}

// --- Tabs ---
function showTab(t) {
    $('#tab-detail').classList.toggle('active', t === 'detail');
    $('#tab-mermaid').classList.toggle('active', t === 'mermaid');
    $('#panel-detail').classList.toggle('hidden', t !== 'detail');
    $('#panel-mermaid').classList.toggle('hidden', t !== 'mermaid');
}
$('#tab-detail').onclick = () => showTab('detail');
$('#tab-mermaid').onclick = () => showTab('mermaid');

// --- Mermaid source (grouped tree) ---
function mermaidSource() {
    const lines = ['flowchart TD'];
    lines.push(`  staff["Hospital staff"] --> frontend["React screens"] --> routing["Web routing"]`);
    for (const g of GROUPS) {
        lines.push(`  subgraph ${g.id}["${g.label}"]`);
        for (const mod of g.modules) {
            const m = byName(mod);
            lines.push(
                `    ${mod}["${esc(MOD_TITLES[mod] || mod)}<br/>${m.proses.length} submodul · ${m.tabel.length} tabel"]`,
            );
            for (const p of m.proses) lines.push(`    ${mod} --> ${p.id.replace(/[^a-z0-9]/gi, '_')}["${p.id}"]`);
        }
        lines.push('  end');
    }
    for (const [f, t, label] of EDGES) {
        if (f === 'pengguna' || f === 'frontend' || f === 'routing') continue;
        lines.push(`  ${f} -->|${label}| ${t}`);
    }
    lines.push(`  routing --> pelayanan`);
    lines.push(`  routing --> gudang`);
    lines.push(`  routing --> bridging`);
    lines.push(`  routing --> pendaftaran`);
    return lines.join('\n');
}
$('#mermaid-src').textContent = mermaidSource();
$('#copy-mermaid').onclick = async () => {
    try {
        await navigator.clipboard.writeText(mermaidSource());
        $('#copy-mermaid').textContent = 'Tersalin ✓';
    } catch {
        $('#copy-mermaid').textContent = 'Gagal — salin manual';
    }
    setTimeout(() => ($('#copy-mermaid').textContent = 'Salin'), 1600);
};
$('#dl-mermaid').onclick = () => {
    const a = document.createElement('a');
    a.href = URL.createObjectURL(new Blob([mermaidSource()], { type: 'text/plain' }));
    a.download = 'medisarva-v2-diagram.mmd';
    a.click();
    URL.revokeObjectURL(a.href);
};

// --- Search ---
$('#search').addEventListener('input', (e) => {
    const q = e.target.value.trim().toLowerCase();
    document.querySelectorAll('.node.found').forEach((n) => n.classList.remove('found'));
    if (!q) return;
    for (const m of modules) {
        const hit =
            m.nama.toLowerCase().includes(q) ||
            m.proses.some((p) => p.id.includes(q) || p.nama.toLowerCase().includes(q)) ||
            m.tabel.some((t) => t.includes(q)) ||
            m.ui.some((u) => u.toLowerCase().includes(q));
        if (hit) document.querySelectorAll(`.node[data-id="${m.nama}"]`).forEach((n) => n.classList.add('found'));
    }
});
$('#search').addEventListener('keydown', (e) => {
    if (e.key !== 'Enter') return;
    const first = document.querySelector('.node.found');
    if (first) select(first.dataset.id);
});

render();
overview();
