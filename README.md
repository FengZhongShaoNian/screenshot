一款支持Wayland环境的命令行截图工具。

用法：
```shell
./screenshot /path/to/save/your/image.png
```

建议搭配[annotator](https://github.com/FengZhongShaoNian/annotator)使用，以便实现一键截图并对图片进行标注的功能：

```shell
#!/bin/bash

mkdir -p /tmp/screenshot-sticky
time=$(date "+%Y%m%d-%H-%M-%S")
tmp_file="/tmp/screenshot-sticky/${time}.png"
# 使用screenshot工具进行截图并将图片保存到指定的路径
/path/to/screenshot "$tmp_file"
# 截图工具在截图过程中会在用户目录中生成一个screenshot.png文件，可以删掉它以避免污染用户目录
rm ${HOME}/screenshot.png
# 使用annotator对图片进行标注
/path/to/annotator "$tmp_file"

```

对于使用Archlinx的用户，可以使用如下命令来安装：
```shell
paru -S image-annotator-git
# or
#yay -S image-annotator-git
```
