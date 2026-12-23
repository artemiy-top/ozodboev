// Service Worker: напоминания о приёмах пищи
const MEAL_TIMES = {
  breakfast: { hour: 8,  minute: 0, title: '🍳 Пора завтракать!', body: 'Начни день с белков' },
  lunch:     { hour: 13, minute: 0, title: '🍲 Время обеда!',     body: 'Не забудь про овощи' },
  snack:     { hour: 16, minute: 0, title: '🍪 Перекус',          body: 'Фрукты или орехи' },
  dinner:    { hour: 19, minute: 0, title: '🥗 Ужин',             body: 'Лёгкая еда перед сном' }
};

self.addEventListener('install', () => self.skipWaiting());
self.addEventListener('activate', (e) => e.waitUntil(self.clients.claim()));

self.addEventListener('message', (event) => {
  if (event.data && event.data.type === 'SCHEDULE_NOTIFICATIONS') {
    schedule(event.data.meals || []);
  }
});

function schedule(meals) {
  const now = new Date();
  meals.forEach((meal) => {
    const cfg = MEAL_TIMES[meal];
    if (!cfg) return;
    const when = new Date();
    when.setHours(cfg.hour, cfg.minute, 0, 0);
    if (when <= now) when.setDate(when.getDate() + 1);
    setTimeout(() => {
      self.registration.showNotification(cfg.title, { body: cfg.body, tag: meal });
    }, when - now);
  });
}