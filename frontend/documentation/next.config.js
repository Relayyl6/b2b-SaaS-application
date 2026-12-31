/** @type {import('next').NextConfig} */
const nextConfig = {
  reactStrictMode: true,
  transpilePackages: ['fabric-io'],
  images: {
    remotePatterns: [
      {
        protocol: 'https',
        hostname: 'res.cloudinary.com',
      },
    ],
  },
  async rewrites() {
    const gateway = process.env.NEXT_PUBLIC_GATEWAY_URL || 'http://localhost:8080';
    const analytics = process.env.NEXT_PUBLIC_ANALYTICS_URL || 'http://localhost:3007';
    return [
      { source: '/api/reports/:path*', destination: `${analytics}/reports/:path*` },
      { source: '/api/reports', destination: `${analytics}/reports` },
      { source: '/api/recommendations/:path*', destination: `${analytics}/recommendations/:path*` },
      { source: '/api/analytics-root', destination: `${analytics}/` },
      { source: '/api/healthz', destination: `${analytics}/healthz` },
      { source: '/api/readyz', destination: `${analytics}/readyz` },
      { source: '/api/:path*', destination: `${gateway}/api/v1/:path*` },
    ]
  },
}
module.exports = nextConfig