const fs = require('fs');
const path = require('path');
const { execSync } = require('child_process');

const version = process.argv[2];
if (!version) {
  console.error('Please provide a version number (e.g., node update-version.js 3.1.0)');
  process.exit(1);
}

// Helper to update a JSON file
function updateJson(filePath, change) {
  if (fs.existsSync(filePath)) {
    const content = JSON.parse(fs.readFileSync(filePath, 'utf8'));
    change(content);
    // Detect original indentation
    const original = fs.readFileSync(filePath, 'utf8');
    const indent = original.includes('\t') ? '\t' : 2;
    fs.writeFileSync(filePath, JSON.stringify(content, null, indent) + '\n');
    console.log(`Updated ${path.relative(__dirname, filePath)} to version ${content.version}`);
  }
}

// 1. Update Root package.json
updateJson(path.join(__dirname, 'package.json'), (json) => { json.version = version; });

// 2. Update Root package-lock.json (if exists)
updateJson(path.join(__dirname, 'package-lock.json'), (json) => { 
  json.version = version;
  if (json.packages && json.packages['']) {
    json.packages[''].version = version;
  }
});

// 3. Update Native package.json
updateJson(path.join(__dirname, 'src', 'native', 'package.json'), (json) => { json.version = version; });

// 4. Update Companion Module
const companionPath = path.join(__dirname, 'companion-module');
if (fs.existsSync(companionPath)) {
  console.log('Updating companion-module...');
  try {
    // We use their own script to ensure it does everything correctly
    execSync(`node scripts/set-version.js ${version}`, { cwd: companionPath, stdio: 'inherit' });
    
    // Also update companion package-lock if it exists
    updateJson(path.join(companionPath, 'package-lock.json'), (json) => { 
      json.version = version;
      if (json.packages && json.packages['']) {
        json.packages[''].version = version;
      }
    });
  } catch (err) {
    console.error('Failed to update companion module version automatically:', err.message);
  }
}

// 5. Update App.vue
const appVuePath = path.join(__dirname, 'src', 'renderer', 'App.vue');
if (fs.existsSync(appVuePath)) {
  let appVue = fs.readFileSync(appVuePath, 'utf8');
  const currentYear = new Date().getFullYear();
  const newCopyrightText = `${currentYear} - with ❤️ from Simon &amp; Stocke`;

  // Regex to find the copyright div in App.vue
  appVue = appVue.replace(
    /<div class="copy">.*?version: {{ appversion }}<\/div>/,
    `<div class="copy">${newCopyrightText} version: {{ appversion }}</div>`
  );

  fs.writeFileSync(appVuePath, appVue);
  console.log(`Updated App.vue with year ${currentYear} and new copyright text.`);
}
