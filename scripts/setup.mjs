// Prepares a fresh checkout for development: `npm run setup` (add `-- --no-docker` to use your own PostgreSQL).
import { spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const isWindows = process.platform === 'win32';
const useDocker = !process.argv.includes('--no-docker');

step('Environment file', () => {
    if (existsSync(join(root, '.env'))) {
        console.log('.env already exists, keeping it.');
        return;
    }
    copyFileSync(join(root, '.env.example'), join(root, '.env'));
    console.log('Created .env from .env.example.');
});

step('Database', () => {
    if (!useDocker) {
        console.log('Skipping Docker (--no-docker). Make sure DATABASE_URL in .env points to a running PostgreSQL.');
        return;
    }
    if (!succeeds('docker', ['compose', 'version'])) {
        fail(
            'Docker Compose was not found. Install Docker, or run `npm run setup -- --no-docker` with your own PostgreSQL.',
        );
    }
    run('docker', ['compose', 'up', '-d', '--wait']);
});

step('Frontend dependencies', () => {
    run('npm', ['ci']);
});

const app = laravelCommand();

step('Application key', () => {
    if (/^APP_KEY=\S+/m.test(readFileSync(join(root, '.env'), 'utf8'))) {
        console.log('APP_KEY is already set, keeping it.');
        return;
    }
    run(app.command, [...app.args, 'key:generate']);
});

step('Migrations', () => {
    run(app.command, [...app.args, 'migrate', '--no-interaction']);
});

console.log('\nAnvilPress is ready. Start it with `laravel dev` (or `npm run dev`) and open http://127.0.0.1:8000');

function step(title, action) {
    console.log(`\n==> ${title}`);
    action();
}

function run(command, args) {
    const result = spawnSync(command, args, { cwd: root, stdio: 'inherit', shell: isWindows });
    if (result.status !== 0) {
        fail(`\`${[command, ...args].join(' ')}\` failed.`);
    }
}

function succeeds(command, args) {
    return spawnSync(command, args, { cwd: root, stdio: 'ignore', shell: isWindows }).status === 0;
}

// Herd and the old Composer installer also ship a `laravel` binary, so check that it is the Rust CLI...
function laravelCommand() {
    const version = spawnSync('laravel', ['--version'], { cwd: root, encoding: 'utf8', shell: isWindows });
    if (version.status === 0 && version.stdout.startsWith('Laravel CLI')) {
        return { command: 'laravel', args: [] };
    }
    console.log('\nLaravel CLI not found, falling back to `cargo run --`.');
    return { command: 'cargo', args: ['run', '--quiet', '--'] };
}

function fail(message) {
    console.error(`\nSetup failed: ${message}`);
    process.exit(1);
}
