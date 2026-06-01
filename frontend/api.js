// Thin fetch() wrapper for Julia-Merit backend API.
// Throws the error envelope ({ code, message, fields? }) on non-OK responses.

async function apiCall(url, options = {}, timeoutMs = 120000) {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), timeoutMs);
  let res;
  try {
    res = await fetch(url, { ...options, signal: controller.signal });
  } catch (err) {
    clearTimeout(timer);
    if (err.name === 'AbortError') {
      throw { code: 'timeout', message: 'Request timed out. Please try again.' };
    }
    throw { code: 'network_error', message: 'Network error: ' + (err.message || 'could not reach server.') };
  }
  clearTimeout(timer);

  let body;
  try {
    body = await res.json();
  } catch {
    throw { code: 'parse_error', message: `Server returned non-JSON response (HTTP ${res.status}).` };
  }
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
