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
The **name** attribute is the name of the directory being created, while any file you put inside, will correspond to a file inside the directory.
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
All commands run here, must be on path, or an error will pop up.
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
## Adding User Options
The **id** attribute can be used in any future `<file>` and `<run>` options, to paste user input in the text section by using the `@name_in_id` syntax.

``` xml
<?xml version="1.0" encoding="UTF-8"?>
<TemplateCommand>
    <list>
        <list>
            <option_any id="project_name" >
                Here you put some stuff you want to say to the user.
            </option_any>
        </list>
        <list>
            <file name="file.txt" >
                man put some template @project_name
            </file>
        </list>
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