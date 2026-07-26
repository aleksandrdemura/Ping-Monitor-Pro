// pingmonitor_js.js — Ping Monitor с графиками на JavaScript (Node.js)

const { exec } = require('child_process');
const readline = require('readline');

const HOST = '8.8.8.8';
const INTERVAL = 1;
const MAX_POINTS = 60;

let pings = [];
let stats = { min: 0, max: 0, avg: 0, loss: 0 };

function ping(callback) {
    const cmd = process.platform === 'win32' ? `ping -n 1 ${HOST}` : `ping -c 1 ${HOST}`;
    exec(cmd, (err, stdout) => {
        if (err) {
            callback(-1);
            return;
        }
        const match = stdout.match(/time[=<](\d+\.?\d*)\s*ms/i);
        if (match) {
            callback(parseFloat(match[1]));
        } else {
            callback(-1);
        }
    });
}

function updateStats() {
    const vals = pings.filter(p => p > 0);
    if (vals.length > 0) {
        stats.min = Math.min(...vals);
        stats.max = Math.max(...vals);
        stats.avg = vals.reduce((a,b) => a+b, 0) / vals.length;
        stats.loss = (1 - vals.length / pings.length) * 100;
    } else {
        stats.min = stats.max = stats.avg = 0;
        stats.loss = 0;
    }
}

function drawGraph() {
    console.clear();
    console.log('🌐 Ping Monitor Pro — JavaScript Edition');
    console.log(`Хост: ${HOST}  |  Интервал: ${INTERVAL}с`);
    console.log(`Статистика: мин=${stats.min.toFixed(1)}ms  макс=${stats.max.toFixed(1)}ms  сред=${stats.avg.toFixed(1)}ms  потерь=${stats.loss.toFixed(1)}%`);
    console.log('\nГрафик задержки (последние 60 сек):');
    if (pings.length === 0) return;
    const maxPing = Math.max(...pings) || 1;
    const height = 10;
    for (let level = height; level > 0; --level) {
        const threshold = maxPing * level / height;
        process.stdout.write(`${String(Math.round(threshold)).padStart(3)}ms `);
        for (let i = 0; i < Math.min(60, pings.length); ++i) {
            process.stdout.write(pings[i] >= threshold ? '█' : ' ');
        }
        console.log();
    }
    process.stdout.write('     ');
    for (let i = 0; i < Math.min(60, pings.length); ++i) process.stdout.write(String(i % 10));
    console.log();
}

function main() {
    console.log('Нажмите Ctrl+C для выхода.');
    setInterval(() => {
        ping((p) => {
            pings.push(p);
            if (pings.length > MAX_POINTS) pings.shift();
            updateStats();
            drawGraph();
        });
    }, INTERVAL * 1000);
}

main();
