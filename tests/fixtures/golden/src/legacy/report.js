const db = require('../infra/db');
const fs = require('node:fs');
module.exports = () => db.openDb() + fs.existsSync('x');
