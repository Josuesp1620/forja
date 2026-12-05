export default {
  '/api': {
    target: process.env.FORJA_SERVER ?? 'http://127.0.0.1:8090',
    secure: false,
  },
};
