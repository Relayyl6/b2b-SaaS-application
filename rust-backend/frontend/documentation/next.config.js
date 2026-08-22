/** @type {import('next').NextConfig} */
const nextConfig = {
  reactStrictMode: true,
  images: { domains: ['res.cloudinary.com'] },
  async rewrites() {
    return [
      { source: '/api/:path*', destination: 'http://localhost:8080/api/v1/:path*' },
    ]
  },
}
module.exports = nextConfig