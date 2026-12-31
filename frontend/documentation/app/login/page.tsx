'use client';

import { useState } from 'react';
import { useRouter } from 'next/navigation';

export default function LoginPage() {
  const router = useRouter();
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [loading, setLoading] = useState(false);

  const handleLogin = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    // TODO: Wire up actual fetch to POST http://localhost:8080/api/v1/users/signin
    
    // Simulating API latency
    setTimeout(() => {
      setLoading(false);
      // For now, redirect straight to the dashboard
      router.push('/dashboard');
    }, 800);
  };

  return (
    <div className="min-h-screen bg-background flex flex-col items-center justify-center p-4">
      <div className="w-full max-w-[400px] flex flex-col gap-8">
        
        {/* Branding */}
        <div className="flex flex-col gap-2 text-center">
          <div className="w-10 h-10 bg-primary rounded-lg mx-auto mb-2 flex items-center justify-center shadow-[0_4px_14px_0_rgba(83,58,253,0.39)]">
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="white" strokeWidth="2.5" strokeLinecap="round" strokeLinejoin="round">
              <path d="m3 9 9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />
              <polyline points="9 22 9 12 15 12 15 22" />
            </svg>
          </div>
          <h1 className="text-2xl font-light tracking-tight text-foreground">Sign in to CaaS Platform</h1>
          <p className="text-muted-foreground text-sm">Enter your tenant credentials to continue.</p>
        </div>

        {/* Login Form */}
        <div className="bg-card border border-border p-8 rounded-xl shadow-[0_8px_24px_rgba(0,55,112,0.04),0_2px_6px_rgba(0,55,112,0.04)]">
          <form onSubmit={handleLogin} className="flex flex-col gap-5">
            <div className="flex flex-col gap-1.5">
              <label className="text-[13px] font-medium text-foreground tracking-[-0.39px]" htmlFor="email">Email</label>
              <input 
                id="email"
                type="email" 
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                placeholder="admin@acme.com"
                className="bg-canvas border border-input text-ink text-[15px] p-2 px-3 rounded-md focus:outline-none focus:border-primary focus:ring-1 focus:ring-primary transition-colors"
                required
              />
            </div>
            
            <div className="flex flex-col gap-1.5">
              <div className="flex justify-between items-center">
                <label className="text-[13px] font-medium text-foreground tracking-[-0.39px]" htmlFor="password">Password</label>
                <a href="#" className="text-primary text-[13px] hover:underline">Forgot?</a>
              </div>
              <input 
                id="password"
                type="password" 
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                placeholder="••••••••"
                className="bg-canvas border border-input text-ink text-[15px] p-2 px-3 rounded-md focus:outline-none focus:border-primary focus:ring-1 focus:ring-primary transition-colors"
                required
              />
            </div>

            <button 
              type="submit" 
              disabled={loading}
              className="mt-2 bg-primary text-primary-foreground hover:bg-primary-press active:bg-primary-press w-full py-2.5 rounded-full text-[16px] tracking-tight font-medium transition-colors shadow-[0_4px_14px_0_rgba(83,58,253,0.39)] disabled:opacity-50"
            >
              {loading ? 'Signing in...' : 'Sign In'}
            </button>
          </form>
        </div>

        {/* Footer */}
        <div className="text-center text-[13px] text-muted-foreground tracking-[-0.39px]">
          Don't have an account? <a href="/signup" className="text-primary hover:underline">Request early access</a>
        </div>
      </div>
    </div>
  );
}