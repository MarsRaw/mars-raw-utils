FROM fedora:44

WORKDIR /build

# libssl needed for build. ImageMagick needed for image processing
RUN dnf group install -y development-tools
RUN dnf install -y strace ImageMagick perl perl-FindBin openssl-devel pkg-config libudev-devel curl ca-certificates && dnf clean all

RUN bash -c "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y"

ENV PATH="/root/.cargo/bin:${PATH}"

# Download and install Miniforge
ENV CONDA_DIR=/opt/conda
ENV PATH=$CONDA_DIR/bin:$PATH

RUN curl -fsSL "https://github.com/conda-forge/miniforge/releases/latest/download/Miniforge3-$(uname)-$(uname -m).sh" -o /tmp/miniforge.sh && \
    bash /tmp/miniforge.sh -b -p $CONDA_DIR && \
    rm /tmp/miniforge.sh && \
    conda clean --all -f -y

RUN ln -s $CONDA_DIR/etc/profile.d/conda.sh /etc/profile.d/conda.sh && \
    ln -s $CONDA_DIR/etc/profile.d/mamba.sh /etc/profile.d/mamba.sh && \
    echo "conda activate base" >> ~/.bashrc

RUN conda install opencv scipy tifffile

# Copy project resources
COPY . .

# Test MRU
#RUN cargo test  -p mru -p mru-cli

# Build and install MRU
RUN cargo install --path crates/mru-cli

# Create and populate calibration data folder
RUN mkdir ~/.marsdata/
RUN cp -vr mars-raw-utils-data/caldata/* ~/.marsdata/

# Create and populate scripts
RUN mkdir -p /data/bin
RUN cp examples/*sh /data/bin
RUN cp examples/*py /data/bin
RUN chmod +x /data/bin/*sh

# Create and populate userdir bin scripts
RUN mkdir ~/bin
RUN cp examples/go.sh ~/bin/
RUN cp examples/get.sh ~/bin/
RUN chmod +x ~/bin/*sh

# Expand $PATH
ENV PATH="$PATH:/data/bin:~/bin"

# Symlink data path shortcut
RUN ln -s /data ~/data

# Shortcut aliases
RUN echo 'alias go=". /data/bin/go.sh"' >> ~/.bashrc
RUN echo 'alias get=". /data/bin/get.sh"' >> ~/.bashrc
RUN echo 'alias m20="cd /data/M20"' >> ~/.bashrc
RUN echo 'alias msl="cd /data/MSL"' >> ~/.bashrc
RUN echo 'alias insight="cd /data/NSYT"' >> ~/.bashrc
RUN echo 'alias psyche="cd /data/PSYCHE"' >> ~/.bashrc

# Mission data root directories
RUN mkdir -p /data/MSL
RUN mkdir -p /data/M20
RUN mkdir -p /data/NSYT
RUN mkdir -p /data/PSYCHE

# Starting shell $CWD
WORKDIR /data