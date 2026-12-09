import * as path from 'path'
import webpack from 'webpack'
import merge from 'webpack-merge'
import HtmlWebpackPlugin from 'html-webpack-plugin'
import MiniCssExtractPlugin from 'mini-css-extract-plugin'
import * as fs from 'fs'
import { getReplacements } from './app-info'
import * as common from './webpack.common'

const frontendDir = path.resolve(__dirname, '..', 'src-tauri', 'frontend')

/** Copies the static resources the Electron build script (script/build.ts)
 *  used to put next to the bundle: static/, emoji/, emoji.json, licenses. */
class CopyStaticPlugin {
  apply(compiler: webpack.Compiler) {
    compiler.hooks.afterEmit.tap('CopyStatic', () => {
      const dest = path.join(frontendDir, 'static')
      fs.rmSync(dest, { recursive: true, force: true })
      const st = path.join(__dirname, 'static')
      fs.cpSync(path.join(st, 'linux'), dest, { recursive: true })
      fs.cpSync(path.join(st, 'common'), dest, { recursive: true, force: false })
      fs.rmSync(path.join(dest, 'logos'), { recursive: true, force: true })
      fs.rmSync(path.join(dest, 'windows-logo-64x64@2x.png'), { force: true })
      fs.rmSync(path.join(dest, 'pretext-draft.md'), { force: true })
      // Disabled: only adding existing repositories (saves ~1.37 MB)
      fs.rmSync(path.join(dest, 'gitignore'), { recursive: true, force: true })
      fs.rmSync(path.join(dest, 'choosealicense.com'), { recursive: true, force: true })
      // generateLicenses(dest)
    })
  }
}

/*
function generateLicenses(dest: string) {
  // eslint-disable-next-line @typescript-eslint/no-var-requires
  const frontMatter = require('front-matter')
  const dir = path.join(dest, 'choosealicense.com', '_licenses')
  const licenses = []
  for (const f of fs.readdirSync(dir)) {
    const r = frontMatter(fs.readFileSync(path.join(dir, f), 'utf8'))
    const hidden = r.attributes.hidden === undefined || r.attributes.hidden
    if (!hidden) {
      licenses.push({
        name: r.attributes.nickname || r.attributes.title,
        featured: r.attributes.featured || false,
        hidden,
        body: `${r.body.trim()}\n`,
      })
    }
  }
  fs.writeFileSync(path.join(dest, 'available-licenses.json'), JSON.stringify(licenses))
  fs.rmSync(path.join(dest, 'choosealicense.com'), { recursive: true, force: true })
}
*/


const shim = (n: string) => path.resolve(__dirname, 'shims', n)

// Tauri build of the renderer: same React UI, no Node/Electron at runtime.
const config: webpack.Configuration = {
  mode: 'production',
  devtool: false,
  target: 'web',
  entry: { renderer: path.resolve(__dirname, 'shims/bootstrap') },
  output: {
    filename: '[name].js',
    path: frontendDir,
  },
  externals: ['7zip'],
  optimization: { emitOnErrors: false, splitChunks: { chunks: 'async' }, minimize: process.env.TAURI_DEBUG_BUNDLE !== '1' },
  module: {
    rules: [
      {
        test: /\.tsx?$/,
        include: [path.resolve(__dirname, 'src'), path.resolve(__dirname, 'shims')],
        use: [{ loader: 'ts-loader', options: { transpileOnly: true } }],
      },
      { test: /\.(scss|css)$/, use: [MiniCssExtractPlugin.loader, 'css-loader', 'sass-loader'] },
      { test: /\.(jpe?g|png|gif|ico)$/, type: 'asset/resource' },
      { test: /\.cmd$/, type: 'asset/resource' },
    ],
  },
  resolve: {
    extensions: ['.js', '.ts', '.tsx'],
    alias: {
      electron$: shim('electron.ts'),
      dugite$: shim('dugite.ts'),
      fs$: shim('fs.ts'),
      child_process$: shim('child_process.ts'),
      os$: shim('os.ts'),
      net$: shim('net.ts'),
      [path.resolve(__dirname, 'src/main-process/ipc-webcontents')]: shim('ipc-webcontents.ts'),
      path$: shim('path.ts'),
      'registry-js$': shim('registry.ts'),
      'react-confetti$': shim('empty-component.ts'),
      url$: shim('url.ts'),
      'fs/promises$': shim('fs-promises.ts'),
      'keytar-forked$': shim('keytar.ts'),
      'fs-admin-forked$': shim('stub.ts'),
      'desktop-notifications$': shim('desktop-notifications.ts'),
      'source-map-support$': shim('stub.ts'),
      'fs-extra$': shim('fs.ts'),
    },
    fallback: {
      
      util: require.resolve('util/'),
      stream: require.resolve('stream-browserify'),
      crypto: require.resolve('crypto-browserify'),
      events: require.resolve('events/'),
      buffer: require.resolve('buffer/'),
      process: require.resolve('process/browser'),
      assert: require.resolve('assert/'),
      vm: false,
      timers: false,
      module: false,
      tty: false,
      zlib: false,
      http: false,
      https: false,
    },
  },
  node: { __dirname: false, __filename: false },
  plugins: [
    new CopyStaticPlugin(),
    new HtmlWebpackPlugin({
      template: path.join(__dirname, 'static', 'index.html'),
      chunks: ['renderer'],
    }),
    new MiniCssExtractPlugin({ filename: 'renderer.css' }),
    new webpack.ProvidePlugin({
      Buffer: ['buffer', 'Buffer'],
      process: 'process/browser',
    }),
    new webpack.DefinePlugin(
      Object.assign({}, getReplacements(), {
        __PROCESS_KIND__: JSON.stringify('ui'),
        global: 'window',
        __dirname: 'window.__APP_DIR__',
      })
    ),
  ],
}

// Start from a clean output directory (both bundles write into it).
fs.rmSync(frontendDir, { recursive: true, force: true })

const highlighter = merge({}, common.highlighter, {
  mode: 'production',
  devtool: false,
  output: { path: frontendDir },
  optimization: { minimize: process.env.TAURI_DEBUG_BUNDLE !== '1' },
})

export default [merge({}, config), highlighter]
