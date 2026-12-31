import React from 'react';

export default function Footer() {
  return (
    <footer className="border-t border-[#1c1c24] pt-20 pb-10 px-6 lg:px-12 bg-[#0a0a0e] text-[#8c8c9a]">
      <div className="max-w-[1200px] mx-auto">
        <div className="grid grid-cols-2 md:grid-cols-4 lg:grid-cols-6 gap-x-8 gap-y-12 mb-16">
          
          {/* Column 1: Logo & Newsletter (Spans 2 columns on lg) */}
          <div className="col-span-2 flex flex-col items-start">
            <div className="flex items-center justify-center w-12 h-12 rounded-2xl bg-[#121218] border border-white/5 mb-8 shadow-[0_4px_20px_rgba(0,0,0,0.5)]">
              <svg width="24" height="24" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg" className="w-6 h-6">
                <rect x="4" y="3" width="5" height="18" rx="2.5" fill="url(#footer-grad-1)" />
                <rect x="11" y="3" width="10" height="5" rx="2.5" fill="url(#footer-grad-2)" />
                <rect x="11" y="10" width="6" height="5" rx="2.5" fill="url(#footer-grad-3)" />
                <defs>
                  <linearGradient id="footer-grad-1" x1="4" y1="3" x2="9" y2="21" gradientUnits="userSpaceOnUse">
                    <stop stopColor="#7c5cff" />
                    <stop offset="1" stopColor="#5b3ecd" />
                  </linearGradient>
                  <linearGradient id="footer-grad-2" x1="11" y1="3" x2="21" y2="8" gradientUnits="userSpaceOnUse">
                    <stop stopColor="#a996ff" />
                    <stop offset="1" stopColor="#8c75ff" />
                  </linearGradient>
                  <linearGradient id="footer-grad-3" x1="11" y1="10" x2="17" y2="15" gradientUnits="userSpaceOnUse">
                    <stop stopColor="#5fd58a" />
                    <stop offset="1" stopColor="#3eb46b" />
                  </linearGradient>
                </defs>
              </svg>
            </div>
            
            <div className="flex items-center gap-2 mb-2">
              <div className="w-1.5 h-1.5 bg-[#7c5cff] rounded-sm"></div>
              <span className="text-[10px] font-bold tracking-widest text-white/50 uppercase">Newsletter</span>
            </div>
            <p className="text-[14px] text-white font-medium mb-4">Stay in touch with all things Fabric</p>
            <button className="px-5 py-2.5 bg-[#7c5cff] hover:bg-[#6b4ce6] text-white text-[13px] font-semibold rounded-lg transition-colors shadow-[0_0_15px_rgba(124,92,255,0.4)]">
              Subscribe
            </button>
          </div>

          {/* Links Columns */}
          <div className="flex flex-col gap-4">
            <h3 className="text-white font-semibold text-[14px] mb-1">Product</h3>
            <a href="#" className="text-[13px] hover:text-white transition-colors">Documentation</a>
            <a href="#" className="text-[13px] hover:text-white transition-colors">API Reference</a>
            <a href="#" className="text-[13px] hover:text-white transition-colors">Fabric CLI</a>
            <a href="#" className="text-[13px] hover:text-white transition-colors">Integrations</a>
            <a href="#" className="text-[13px] hover:text-white transition-colors">Changelog</a>
            <a href="#" className="text-[13px] hover:text-white transition-colors">Pricing</a>
          </div>

          <div className="flex flex-col gap-4">
            <h3 className="text-white font-semibold text-[14px] mb-1">Resources</h3>
            <a href="#" className="text-[13px] hover:text-white transition-colors">Blog</a>
            <a href="#" className="text-[13px] hover:text-white transition-colors">Community</a>
            <a href="#" className="text-[13px] hover:text-white transition-colors">Experts</a>
            <a href="#" className="text-[13px] hover:text-white transition-colors">Trust Center</a>
            <a href="#" className="text-[13px] hover:text-white transition-colors">Help Center</a>
            <a href="#" className="text-[13px] hover:text-white transition-colors">Join Discord</a>
          </div>

          <div className="flex flex-col gap-4">
            <h3 className="text-white font-semibold text-[14px] mb-1">Company</h3>
            <a href="#" className="text-[13px] hover:text-white transition-colors">About Us</a>
            <a href="#" className="text-[13px] hover:text-white transition-colors">Customers</a>
            <a href="#" className="text-[13px] hover:text-white transition-colors">Careers</a>
            <a href="#" className="text-[13px] hover:text-white transition-colors">Partners</a>
            <a href="#" className="text-[13px] hover:text-white transition-colors">Contact</a>
            <a href="#" className="text-[13px] hover:text-white transition-colors">Branding</a>
          </div>

          <div className="flex flex-col gap-4">
            <h3 className="text-white font-semibold text-[14px] mb-1">Legal</h3>
            <a href="#" className="text-[13px] hover:text-white transition-colors">Terms of Service</a>
            <a href="#" className="text-[13px] hover:text-white transition-colors">Privacy Policy</a>
            <a href="#" className="text-[13px] hover:text-white transition-colors">Cookie Policy</a>
            <a href="#" className="text-[13px] hover:text-white transition-colors">Acceptable Use</a>
            <a href="#" className="text-[13px] hover:text-white transition-colors">Security</a>
          </div>

        </div>

        {/* Bottom row */}
        <div className="pt-8 border-t border-white/5 flex flex-col md:flex-row items-center justify-between gap-6 text-[12px]">
          <div className="flex flex-wrap items-center justify-center md:justify-start gap-4 md:gap-8">
            <span>© 2026 Fabric Inc.</span>
            
            <div className="flex items-center gap-2 cursor-pointer hover:text-white transition-colors">
              <span className="relative flex h-2 w-2">
                <span className="animate-ping absolute inline-flex h-full w-full rounded-full bg-[#5fd58a] opacity-75"></span>
                <span className="relative inline-flex rounded-full h-2 w-2 bg-[#5fd58a]"></span>
              </span>
              All Systems Operational
            </div>

            <div className="flex items-center gap-2 cursor-pointer hover:text-white transition-colors">
              <svg className="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth="1.5" d="M9 12l2 2 4-4m5.618-4.016A11.955 11.955 0 0112 2.944a11.955 11.955 0 01-8.618 3.04A12.02 12.02 0 003 9c0 5.591 3.824 10.29 9 11.622 5.176-1.332 9-6.03 9-11.622 0-1.042-.133-2.052-.382-3.016z" /></svg>
              Your Privacy Choices
            </div>
          </div>

          <div className="flex items-center gap-6">
            {/* Social Icons */}
            <a href="#" className="hover:text-white transition-colors">
              <svg className="w-5 h-5" fill="currentColor" viewBox="0 0 24 24"><path fillRule="evenodd" d="M12 2C6.477 2 2 6.484 2 12.017c0 4.425 2.865 8.18 6.839 9.504.5.092.682-.217.682-.483 0-.237-.008-.868-.013-1.703-2.782.605-3.369-1.343-3.369-1.343-.454-1.158-1.11-1.466-1.11-1.466-.908-.62.069-.608.069-.608 1.003.07 1.531 1.032 1.531 1.032.892 1.53 2.341 1.088 2.91.832.092-.647.35-1.088.636-1.338-2.22-.253-4.555-1.113-4.555-4.951 0-1.093.39-1.988 1.029-2.688-.103-.253-.446-1.272.098-2.65 0 0 .84-.27 2.75 1.026A9.564 9.564 0 0112 6.844c.85.004 1.705.115 2.504.337 1.909-1.296 2.747-1.027 2.747-1.027.546 1.379.202 2.398.1 2.651.64.7 1.028 1.595 1.028 2.688 0 3.848-2.339 4.695-4.566 4.943.359.309.678.92.678 1.855 0 1.338-.012 2.419-.012 2.747 0 .268.18.58.688.482A10.019 10.019 0 0022 12.017C22 6.484 17.522 2 12 2z" clipRule="evenodd" /></svg>
            </a>
            <a href="#" className="hover:text-white transition-colors">
              <svg className="w-5 h-5" fill="currentColor" viewBox="0 0 24 24"><path d="M18.244 2.25h3.308l-7.227 8.26 8.502 11.24H16.17l-5.214-6.817L4.99 21.75H1.68l7.73-8.835L1.254 2.25H8.08l4.713 6.231zm-1.161 17.52h1.833L7.084 4.126H5.117z" /></svg>
            </a>
            <a href="#" className="hover:text-white transition-colors">
              <svg className="w-5 h-5" fill="currentColor" viewBox="0 0 24 24"><path d="M20.317 4.3698a19.7913 19.7913 0 00-4.8851-1.5152.0741.0741 0 00-.0785.0371c-.211.3753-.4447.8648-.6083 1.2495-1.8447-.2762-3.68-.2762-5.4868 0-.1636-.3933-.4058-.8742-.6177-1.2495a.077.077 0 00-.0785-.037 19.7363 19.7363 0 00-4.8852 1.515.0699.0699 0 00-.0321.0277C.5334 9.0458-.319 13.5799.0992 18.0578a.0824.0824 0 00.0312.0561c2.0528 1.5076 4.0413 2.4228 5.9929 3.0294a.0777.0777 0 00.0842-.0276c.4616-.6304.8731-1.2952 1.226-1.9942a.076.076 0 00-.0416-.1057c-.6528-.2476-1.2743-.5495-1.8722-.8923a.077.077 0 01-.0076-.1277c.1258-.0943.2517-.1923.3718-.2914a.0743.0743 0 01.0776-.0105c3.9278 1.7933 8.18 1.7933 12.0614 0a.0739.0739 0 01.0785.0095c.1202.099.246.1981.3728.2924a.077.077 0 01-.0066.1276 12.2986 12.2986 0 01-1.873.8914.0766.0766 0 00-.0407.1067c.3604.698.7719 1.3628 1.225 1.9932a.076.076 0 00.0842.0286c1.961-.6067 3.9495-1.5219 6.0023-3.0294a.077.077 0 00.0313-.0552c.5004-5.177-.8382-9.6739-3.5485-13.6604a.061.061 0 00-.0312-.0286zM8.02 15.3312c-1.1825 0-2.1569-1.0857-2.1569-2.419 0-1.3332.9555-2.4189 2.157-2.4189 1.2108 0 2.1757 1.0952 2.1568 2.419 0 1.3332-.9555 2.4189-2.1569 2.4189zm7.9748 0c-1.1825 0-2.1569-1.0857-2.1569-2.419 0-1.3332.9554-2.4189 2.1569-2.4189 1.2108 0 2.1757 1.0952 2.1568 2.419 0 1.3332-.946 2.4189-2.1568 2.4189Z" /></svg>
            </a>
          </div>
        </div>
      </div>
    </footer>
  );
}
