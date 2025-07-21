const CopyWebpackPlugin = require("copy-webpack-plugin");
const path = require('path');

module.exports = {
  entry: [
	  "webpack-dev-server/client?http://0.0.0.0:8080",
	  "./bootstrap.js"
  ],
  output: {
    path: path.resolve(__dirname, "dist"),
    filename: "bootstrap.js",
  },
  mode: "development",
  devServer: {
    compress: true,
    disableHostCheck: true, 
  },
  plugins: [
    new CopyWebpackPlugin(['index.html'])
  ]
};
