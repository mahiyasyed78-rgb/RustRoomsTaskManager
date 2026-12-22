import React, { useState } from 'react';
import { Navigate, useNavigate } from 'react-router-dom';
import { Armchair, Loader2, LogIn } from 'lucide-react';
import { useAuth } from '../context/AuthContext.jsx';
import FeedbackBanner from '../components/FeedbackBanner.jsx';

export default function LoginPage() {
  const { user, login } = useAuth();
  const navigate = useNavigate();

  const [username, setUsername] = useState('');
  const [password, setPassword] = useState('');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');

  if (user) {
    return <Navigate to="/" replace />;
  }

  async function handleSubmit(event) {
    event.preventDefault();
    setError('');
    setLoading(true);
    try {
      await login(username.trim(), password);
      navigate('/');
    } catch (err) {
      setError(err.message || 'Sign-in failed.');
    } finally {
      setLoading(false);
    }
  }

  function fillDemo(userVal, passVal) {
    setUsername(userVal);
    setPassword(passVal);
    setError('');
  }

  return (
    <div className="login-page">
      <div className="login-card">
        <div style={{ display: 'flex', alignItems: 'center', gap: 12, marginBottom: 18 }}>
          <div className="brand-icon" style={{ width: 42, height: 42 }}>
            <Armchair size={22} />
          </div>
          <div>
            <h1 style={{ margin: 0, fontSize: '1.3rem', fontWeight: 700 }}>RustRoomsTaskManager</h1>
            <p style={{ margin: 0, fontSize: '0.84rem', color: 'var(--text-muted)' }}>
              Rooms, Floor Plan &amp; Kanban (Rust + Axum + SQLite)
            </p>
          </div>
        </div>

        {error && <FeedbackBanner variant="danger">{error}</FeedbackBanner>}

        <form onSubmit={handleSubmit} className="form-stack">
          <div className="form-group">
            <label htmlFor="login-username" className="form-label">
              Username or Email
            </label>
            <input
              id="login-username"
              type="text"
              className="input"
              placeholder="admin or member"
              value={username}
              onChange={(e) => setUsername(e.target.value)}
              required
              autoComplete="username"
            />
          </div>

          <div className="form-group">
            <label htmlFor="login-password" className="form-label">
              Password
            </label>
            <input
              id="login-password"
              type="password"
              className="input"
              placeholder="Enter demo password"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              required
              autoComplete="current-password"
            />
          </div>

          <button type="submit" className="btn btn-primary" disabled={loading} style={{ width: '100%', marginTop: 4 }}>
            {loading ? (
              <>
                <Loader2 size={16} className="spinner" />
                Signing In...
              </>
            ) : (
              <>
                <LogIn size={16} />
                Sign In
              </>
            )}
          </button>
        </form>

        <div className="demo-accounts">
          <div style={{ fontSize: '0.78rem', fontWeight: 600, textTransform: 'uppercase', letterSpacing: '0.04em', color: 'var(--text-muted)', marginBottom: 10 }}>
            Fictional Test Accounts (Click to Fill)
          </div>
          <div className="form-stack" style={{ gap: 8 }}>
            <button
              type="button"
              className="demo-account-btn"
              onClick={() => fillDemo('admin', 'AdminPass123!')}
            >
              <div>
                <div style={{ fontWeight: 600, fontSize: '0.88rem' }}>Admin Account</div>
                <div className="mono" style={{ color: 'var(--text-secondary)' }}>admin / AdminPass123!</div>
              </div>
              <span className="badge badge-primary">Full Access</span>
            </button>

            <button
              type="button"
              className="demo-account-btn"
              onClick={() => fillDemo('member', 'MemberPass123!')}
            >
              <div>
                <div style={{ fontWeight: 600, fontSize: '0.88rem' }}>Regular User (Seat A1 / Table Alpha)</div>
                <div className="mono" style={{ color: 'var(--text-secondary)' }}>member / MemberPass123!</div>
              </div>
              <span className="badge badge-neutral">Scoped</span>
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
