# Syntax for running hetemp
* **create**: Creates a new template file, storing it in AppData if you are on windows. (Currently there is no support for Linux).
* **new**: Loads a template from one that was previously created with `hetemp create <filename>`.
## Backus Naur Form
``` BNF
<he_temp> ::= he_temp <command>

<command> ::= <create> | <new>

<create> ::= create <filename>
<new> ::= new <filename>
```
# Syntax for creating templates
To create new templates you utilize `.xml` files.
## Creating new Files
``` xml
<?xml version="1.0" encoding="UTF-8"?>
<TemplateCommand>
    <list>
        <file name="main.cpp">
#include &lt;iostream&gt;
int main() {
    std::cout &lt;&lt; "Hello, World!";
}
        </file>
    </list>
</TemplateCommand>
``` 
## Creating new Directory
``` xml
<TemplateCommand>
    <list>
        <dir name="src">
            <list>
                <file name="main.cpp">
#include &lt;iostream&gt;
int main() {
    std::cout &lt;&lt; "Hello, World!";
}
                </file>
            </list>
            <list>
                <file name="file.hpp">
#pragma once
int some_func();
                </file>
            </list>
        </dir>
    </list>
</TemplateCommand>
```
## Running a Command
``` xml
<?xml version="1.0" encoding="UTF-8"?>
<TemplateCommand>
    <list>
        <run>
            g++ ./src/main.cpp -o build/main.exe
        </run>
    </list>
</TemplateCommand>
```
# Example
``` xml
<?xml version="1.0" encoding="UTF-8"?>
<TemplateCommand>
    <list>
        <dir name="src">
            <list>
                <file name="main.cpp">
#include &lt;iostream&gt;
int main() {
    std::cout &lt;&lt; "Hello, World!";
}
                </file>
            </list>
        </dir>
    </list>
    <list>
        <dir name="build"/>
    </list>
    <list>
        <run>
            g++ ./src/main.cpp -o build/main.exe
        </run>
    </list>
</TemplateCommand>
```