// Thin fetch() wrapper for Julia-Merit backend API.
// Throws the error envelope ({ code, message, fields? }) on non-OK responses.

async function apiCall(url, options = {}) {
  const res = await fetch(url, options);
  const body = await res.json();
  if (!res.ok) throw body;
  return body;
}

async function parseInvoice(file) {
  const form = new FormData();
  form.append('file', file);
  return apiCall('/api/parse', { method: 'POST', body: form });
}

async function submitInvoice(type, data) {
  return apiCall(`/api/submit/${type}`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(data),
  });
}

async function fetchTaxRates() {
  return apiCall('/api/taxes');
}
